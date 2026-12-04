//! Fixed-length legacy Samsung frames. A stream may hold the start of a second frame.

const FRAME_LEN: usize = 14;
const START: u8 = 0x32;
const END: u8 = 0x34;
const CONTROLLER: u8 = 0xd0;

#[repr(C)]
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Status {
    target_temp: u8,
    room_temp: u8,
    pipe_in: u8,
    pipe_out: u8,
    wind: u8,
    fan: u8,
    mode: u8,
    power: u8,
}

#[repr(C)]
#[derive(Debug, Default)]
pub struct Received {
    src: u8,
    dst: u8,
    command: u8,
    checksum: u8,
    status: Status,
}

#[repr(C)]
pub struct Control {
    dst: u8,
    target_temp: u8,
    room_temp: u8,
    wind: u8,
    fan: u8,
    mode: u8,
    power: u8,
}

#[repr(C)]
pub struct Frame {
    bytes: [u8; FRAME_LEN],
}

#[repr(u8)]
#[derive(Debug, PartialEq, Eq)]
pub enum FrameResult {
    Incomplete,
    InvalidDelimiter,
    InvalidChecksum,
    Complete,
}

fn checksum(bytes: &[u8; FRAME_LEN]) -> u8 {
    bytes[1..12].iter().fold(0, |sum, byte| sum ^ byte)
}

fn decode(bytes: &[u8; FRAME_LEN], out: &mut Received) -> FrameResult {
    if bytes[0] != START || bytes[13] != END {
        return FrameResult::InvalidDelimiter;
    }
    out.checksum = checksum(bytes);
    if out.checksum != bytes[12] {
        return FrameResult::InvalidChecksum;
    }

    out.src = bytes[1];
    out.dst = bytes[2];
    out.command = bytes[3];
    if out.command == 0x20 {
        let wind = bytes[7] >> 3;
        out.status = Status {
            target_temp: bytes[4],
            room_temp: bytes[5],
            pipe_in: bytes[6],
            pipe_out: bytes[11],
            // Some indoor units report zero when powered off.
            wind: if wind == 0 { 31 } else { wind },
            fan: bytes[7] & 0x07,
            mode: bytes[8] & 0x3f,
            power: bytes[8] >> 7,
        };
    }
    FrameResult::Complete
}

/// Inspects only the first complete frame. Status fields are meaningful for Cmd20.
///
/// # Safety
/// When length is at least 14, the caller provides 14 readable bytes and a
/// separate, initialized, writable Received object for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn samsung_non_nasa_decode(
    data: *const u8,
    length: usize,
    out: *mut Received,
) -> FrameResult {
    if length < FRAME_LEN {
        return FrameResult::Incomplete;
    }
    // Both types have byte alignment. Additional bytes belong to the next frame.
    let bytes = unsafe { data.cast::<[u8; FRAME_LEN]>().as_ref() };
    match (bytes, unsafe { out.as_mut() }) {
        (Some(bytes), Some(out)) => decode(bytes, out),
        _ => FrameResult::InvalidDelimiter,
    }
}

fn encode(dst: u8, command: u8, payload: [u8; 8]) -> Frame {
    let mut bytes = [
        START, CONTROLLER, dst, command, 0, 0, 0, 0, 0, 0, 0, 0, 0, END,
    ];
    bytes[4..12].copy_from_slice(&payload);
    bytes[12] = checksum(&bytes);
    Frame { bytes }
}

#[unsafe(no_mangle)]
pub extern "C" fn samsung_non_nasa_request_wind(wind: u8) -> u8 {
    match wind {
        26..=28 => wind, // Vertical, horizontal, four-way.
        _ => 31,         // Stop.
    }
}

fn encode_control(request: &Control) -> Frame {
    let mode = match request.mode {
        0x02 => 1, // Cool.
        0x04 => 2, // Dry.
        0x08 => 3, // Fan.
        0x01 => 4, // Heat.
        _ => 0,    // Auto and unrecognized status modes.
    };
    let fan = match request.fan {
        2 => 0x40,
        4 => 0x80,
        5 | 6 => 0xa0, // High and fresh use the same request value.
        7 => 0xe0,
        _ => 0,
    };
    // The low nibble 4 keeps local remotes enabled.
    let power = if request.power == 0 { 0xc4 } else { 0xf4 };
    encode(
        request.dst,
        0xb0,
        [
            samsung_non_nasa_request_wind(request.wind),
            request.room_temp,
            (request.target_temp & 0x1f) | fan,
            mode,
            power,
            0x21,
            0,
            0,
        ],
    )
}

/// # Safety
/// The caller supplies a readable Control and a separate writable Frame.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn samsung_non_nasa_encode_control(request: *const Control, out: *mut Frame) {
    if let Some(request) = unsafe { request.as_ref() } {
        if !out.is_null() {
            unsafe { out.write(encode_control(request)) };
        }
    }
}

/// # Safety
/// The caller supplies a writable Frame. Registration scheduling belongs to the driver.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn samsung_non_nasa_encode_registration(out: *mut Frame) {
    if !out.is_null() {
        let frame = encode(0xc8, 0xd1, [0xd2, 0, 0, 0, 0, 0, 0, 0]);
        unsafe { out.write(frame) };
    }
}

#[repr(C)]
#[derive(Default)]
pub struct ControlTx {
    due_ms: u32,
    pending: u32,
}

// The driver calls this with an initialized, exclusive ControlTx pointer.
#[unsafe(no_mangle)]
pub extern "C" fn samsung_non_nasa_schedule_control_tx(
    state: &mut ControlTx,
    now: u32,
    delay_ms: u16,
) {
    let due_ms = now.wrapping_add(u32::from(delay_ms));
    if state.pending == 0 || !deadline_reached(due_ms, state.due_ms) {
        state.due_ms = due_ms;
        state.pending = 1;
    }
}

// The driver calls this with an initialized, exclusive ControlTx pointer.
#[unsafe(no_mangle)]
pub extern "C" fn samsung_non_nasa_take_control_tx(state: &mut ControlTx, now: u32) -> bool {
    if state.pending == 0 || !deadline_reached(now, state.due_ms) {
        return false;
    }
    state.pending = 0;
    true
}

// These intervals are shorter than half the 32-bit uptime counter's range.
fn deadline_reached(now: u32, due_ms: u32) -> bool {
    (now.wrapping_sub(due_ms) as i32) >= 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_tx_keeps_the_earliest_window_and_consumes_it_once() {
        let mut state = ControlTx::default();
        assert!(!samsung_non_nasa_take_control_tx(&mut state, 10));
        samsung_non_nasa_schedule_control_tx(&mut state, 10, 40);
        samsung_non_nasa_schedule_control_tx(&mut state, 11, 40);
        samsung_non_nasa_schedule_control_tx(&mut state, 12, 20);

        assert!(!samsung_non_nasa_take_control_tx(&mut state, 31));
        assert!(samsung_non_nasa_take_control_tx(&mut state, 32));
        assert!(!samsung_non_nasa_take_control_tx(&mut state, 51));

        samsung_non_nasa_schedule_control_tx(&mut state, 52, 0);
        assert!(samsung_non_nasa_take_control_tx(&mut state, 52));
    }

    #[test]
    fn control_tx_handles_uptime_rollover() {
        let mut state = ControlTx::default();
        samsung_non_nasa_schedule_control_tx(&mut state, u32::MAX - 3, 6);
        samsung_non_nasa_schedule_control_tx(&mut state, u32::MAX - 2, 6);

        assert!(!samsung_non_nasa_take_control_tx(&mut state, u32::MAX));
        assert!(!samsung_non_nasa_take_control_tx(&mut state, 1));
        assert!(samsung_non_nasa_take_control_tx(&mut state, 2));
        assert!(!samsung_non_nasa_take_control_tx(&mut state, 3));
    }

    // The same two indoor units used by tests/main_test_non_nasa.cpp.
    const HEAT: [u8; 14] = [
        0x32, 0x00, 0xc8, 0x20, 0x4b, 0x50, 0x4e, 0x00, 0x01, 0x10, 0, 0x4e, 0xe2, 0x34,
    ];
    const COOL: [u8; 14] = [
        0x32, 0x01, 0xc8, 0x20, 0x4f, 0x4f, 0x4e, 0xfd, 0x82, 0x1c, 0, 0x4e, 0x8a, 0x34,
    ];

    #[test]
    fn status_has_independent_source_power_and_wind() {
        let mut rx = Received::default();
        assert_eq!(decode(&HEAT, &mut rx), FrameResult::Complete);
        assert_eq!((rx.src, rx.dst, rx.command), (0, 0xc8, 0x20));
        assert_eq!(
            (rx.status.wind, rx.status.mode, rx.status.power),
            (31, 1, 0)
        );
        assert_eq!(decode(&COOL, &mut rx), FrameResult::Complete);
        assert_eq!(
            (rx.src, rx.status.target_temp, rx.status.room_temp),
            (1, 0x4f, 0x4f)
        );
        assert_eq!(
            (
                rx.status.wind,
                rx.status.fan,
                rx.status.mode,
                rx.status.power
            ),
            (31, 5, 2, 1)
        );
    }

    #[test]
    fn stream_boundaries_and_corruption() {
        let mut rx = Received::default();
        for len in 0..14 {
            assert_eq!(
                unsafe { samsung_non_nasa_decode(HEAT.as_ptr(), len, &mut rx) },
                FrameResult::Incomplete
            );
        }
        let mut stream = [0; 28];
        stream[..14].copy_from_slice(&HEAT);
        stream[14..].copy_from_slice(&COOL);
        assert_eq!(
            unsafe { samsung_non_nasa_decode(stream.as_ptr(), stream.len(), &mut rx) },
            FrameResult::Complete
        );
        assert_eq!(rx.src, 0);
        let mut bad = HEAT;
        bad[12] ^= 1;
        assert_eq!(decode(&bad, &mut rx), FrameResult::InvalidChecksum);
        assert_eq!(rx.checksum, HEAT[12]);
        bad[13] = 0;
        assert_eq!(decode(&bad, &mut rx), FrameResult::InvalidDelimiter);
    }

    #[test]
    fn control_matches_recorded_b0_payload() {
        let request = Control {
            dst: 0,
            room_temp: 28,
            target_temp: 24,
            fan: 0,
            wind: 31,
            mode: 2,
            power: 1,
        };
        let frame = encode_control(&request);
        assert_eq!(
            frame.bytes,
            [
                0x32, 0xd0, 0x00, 0xb0, 0x1f, 0x1c, 0x18, 0x01, 0xf4, 0x21, 0, 0, 0xaf, 0x34
            ]
        );
    }

    #[test]
    fn registration_addresses_outdoor_unit_as_controller() {
        let mut frame = Frame {
            bytes: [0; FRAME_LEN],
        };
        unsafe { samsung_non_nasa_encode_registration(&mut frame) };
        assert_eq!(
            frame.bytes,
            [
                0x32, 0xd0, 0xc8, 0xd1, 0xd2, 0, 0, 0, 0, 0, 0, 0, 0x1b, 0x34
            ]
        );
    }
}
