//! Samsung NASA frame boundaries, CRC and message values. Addresses, scheduling
//! and ESPHome entity updates live on the other side of the C ABI.

use core::slice;

const MIN_FRAME: usize = 16;
const MAX_FRAME: usize = 1502;
const TRAILER: usize = 3; // two CRC bytes and the end marker

fn crc16(data: &[u8]) -> u16 {
    let mut crc = 0u16;
    for &byte in data {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    crc
}

fn frame_length(data: &[u8]) -> i16 {
    if data.len() < 4 {
        return 0;
    }
    let total = usize::from(u16::from_be_bytes([data[1], data[2]])) + 2;
    if data[0] != 0x32 || !(MIN_FRAME..=MAX_FRAME).contains(&total) {
        return -1;
    }
    let Some(frame) = data.get(..total) else {
        return 0;
    };
    if frame[total - 1] != 0x34 {
        return -1;
    }
    let crc_offset = total - TRAILER;
    let expected = u16::from_be_bytes([frame[crc_offset], frame[crc_offset + 1]]);
    if crc16(&frame[3..crc_offset]) != expected {
        return -(total as i16);
    }
    total as i16
}

fn finish_frame(frame: &mut [u8]) -> bool {
    if !(MIN_FRAME..=MAX_FRAME).contains(&frame.len()) {
        return false;
    }
    let frame_size = (frame.len() - 2) as u16;
    let crc_offset = frame.len() - TRAILER;
    let crc = crc16(&frame[3..crc_offset]);
    frame[0] = 0x32;
    frame[1..3].copy_from_slice(&frame_size.to_be_bytes());
    frame[crc_offset..crc_offset + 2].copy_from_slice(&crc.to_be_bytes());
    frame[crc_offset + 2] = 0x34;
    true
}

#[repr(C)]
pub struct NasaMessage {
    value: i32,
    number: u16,
    size: u16, // includes the two-byte identifier
}

const _: () = {
    assert!(core::mem::size_of::<NasaMessage>() == 8);
    assert!(core::mem::offset_of!(NasaMessage, value) == 0);
    assert!(core::mem::offset_of!(NasaMessage, number) == 4);
    assert!(core::mem::offset_of!(NasaMessage, size) == 6);
};

fn decode_message(data: &[u8], count: u8) -> Option<NasaMessage> {
    let number = u16::from_be_bytes(data.get(..2)?.try_into().ok()?);
    let payload = &data[2..];
    let (size, value) = match (number >> 9) & 3 {
        0 => (3, i32::from(*payload.first()?)),
        1 => (
            4,
            i32::from(u16::from_be_bytes(payload.get(..2)?.try_into().ok()?)),
        ),
        2 => (6, i32::from_be_bytes(payload.get(..4)?.try_into().ok()?)),
        // Structures occupy the entire message area and have no length prefix.
        _ if count == 1 && payload.len() <= 255 => (data.len() as u16, 0),
        _ => return None,
    };
    Some(NasaMessage {
        value,
        number,
        size,
    })
}

fn encode_message(out: &mut [u8], number: u16, value: u32, structure: &[u8]) -> Option<usize> {
    let be = value.to_be_bytes();
    let le = value.to_le_bytes();
    let payload = match (number >> 9) & 3 {
        0 => &be[3..],
        1 => &be[2..],
        // Historical TX format is little-endian for long variables; RX is big-endian.
        2 => &le[..],
        _ if structure.len() <= 255 => structure,
        _ => return None,
    };
    let size = 2 + payload.len();
    let dst = out.get_mut(..size)?;
    dst[..2].copy_from_slice(&number.to_be_bytes());
    dst[2..].copy_from_slice(payload);
    Some(size)
}

/// Positive = first complete frame length, zero = more bytes needed, negative = discard length.
/// # Safety
/// For nonzero len, data points to len readable bytes for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn samsung_nasa_frame_length(data: *const u8, len: usize) -> i16 {
    if len == 0 {
        return 0;
    }
    if data.is_null() || len > isize::MAX as usize {
        return -1;
    }
    frame_length(unsafe { slice::from_raw_parts(data, len) })
}

/// # Safety
/// frame points to len initialized, exclusively writable bytes including header/trailer space.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn samsung_nasa_finish_frame(frame: *mut u8, len: usize) -> bool {
    if frame.is_null() || !(MIN_FRAME..=MAX_FRAME).contains(&len) {
        return false;
    }
    finish_frame(unsafe { slice::from_raw_parts_mut(frame, len) })
}

/// # Safety
/// data points to len readable bytes ending before the frame CRC, and out to a
/// separate aligned, writable NasaMessage. Only a successful decode writes out.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn samsung_nasa_decode_message(
    data: *const u8,
    len: usize,
    count: u8,
    out: *mut NasaMessage,
) -> bool {
    if data.is_null() || out.is_null() || len > MAX_FRAME {
        return false;
    }
    match decode_message(unsafe { slice::from_raw_parts(data, len) }, count) {
        Some(message) => {
            unsafe { out.write(message) };
            true
        }
        None => false,
    }
}

/// # Safety
/// out points to capacity exclusively writable, initialized bytes. For a
/// nonzero payload_len, payload points to that many readable, nonoverlapping bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn samsung_nasa_encode_message(
    out: *mut u8,
    capacity: usize,
    number: u16,
    value: u32,
    payload: *const u8,
    payload_len: u8,
) -> usize {
    if out.is_null() || capacity > isize::MAX as usize {
        return 0;
    }
    let structure = if payload_len == 0 {
        &[]
    } else if payload.is_null() {
        return 0;
    } else {
        unsafe { slice::from_raw_parts(payload, usize::from(payload_len)) }
    };
    let dst = unsafe { slice::from_raw_parts_mut(out, capacity) };
    encode_message(dst, number, value, structure).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    // From the upstream NASA packet fixture, destination 20.00.02 and 28.0 °C.
    const TEMP: [u8; 20] = [
        0x32, 0, 0x12, 0x80, 0xff, 0, 0x20, 0, 2, 0xc0, 0x13, 0xf2, 1, 0x42, 1, 1, 0x18, 0x6e,
        0x54, 0x34,
    ];

    #[test]
    fn captured_temperature_frame() {
        for end in 0..TEMP.len() {
            assert_eq!(frame_length(&TEMP[..end]), 0);
        }
        assert_eq!(frame_length(&TEMP), 20);
        let mut joined = [0; 40];
        joined[..20].copy_from_slice(&TEMP);
        joined[20..].copy_from_slice(&TEMP);
        assert_eq!(frame_length(&joined), 20);
        let msg = decode_message(&TEMP[13..17], 1).unwrap();
        assert_eq!((msg.number, msg.value, msg.size), (0x4201, 280, 4));
        let mut encoded = [0; 20];
        encoded[3..13].copy_from_slice(&TEMP[3..13]);
        assert_eq!(
            encode_message(&mut encoded[13..17], 0x4201, 280, &[]),
            Some(4)
        );
        assert!(finish_frame(&mut encoded));
        assert_eq!(encoded, TEMP);
    }

    #[test]
    fn invalid_frames_and_message_bounds() {
        let mut bad = TEMP;
        bad[17] ^= 1;
        assert_eq!(frame_length(&bad), -20);
        bad[19] = 0;
        assert_eq!(frame_length(&bad), -1);
        for len in 0..4 {
            assert!(decode_message(&TEMP[13..13 + len], 1).is_none());
        }
        let mut structure = [0; 258];
        structure[0] = 0x46;
        assert!(decode_message(&structure, 1).is_none());
        assert!(decode_message(&structure[..257], 2).is_none());
        assert_eq!(decode_message(&structure[..257], 1).unwrap().size, 257);
        assert_eq!(encode_message(&mut bad[..3], 0x4201, 280, &[]), None);
    }

    #[test]
    fn legacy_long_variable_byte_order() {
        let mut encoded = [0; 6];
        assert_eq!(
            encode_message(&mut encoded, 0x8413, 0x12345678, &[]),
            Some(6)
        );
        assert_eq!(encoded, [0x84, 0x13, 0x78, 0x56, 0x34, 0x12]);
        assert_eq!(decode_message(&encoded, 1).unwrap().value, 0x78563412);
    }
}
