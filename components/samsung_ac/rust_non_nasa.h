#pragma once

#include <cstddef>
#include <cstdint>

// C ABI shared with rust/samsung-wire/src/non_nasa.rs. All payload fields are octets.
enum class NonNasaFrameResult : uint8_t { Incomplete, InvalidDelimiter, InvalidChecksum, Complete };

struct NonNasaWireStatus {
    uint8_t target_temp, room_temp, pipe_in, pipe_out;
    uint8_t wind, fan, mode, power;
};

struct NonNasaWireRx {
    uint8_t src, dst, command, checksum;
    NonNasaWireStatus status;
};

struct NonNasaWireControl {
    uint8_t dst, target_temp, room_temp, wind, fan, mode, power;
};

struct NonNasaWireFrame {
    uint8_t bytes[14];
};

static_assert(sizeof(NonNasaWireRx) == 12 && sizeof(NonNasaWireControl) == 7 && sizeof(NonNasaWireFrame) == 14);

struct NonNasaControlTx {
    uint32_t due_ms;
    uint32_t pending;
};

static_assert(sizeof(NonNasaControlTx) == 8);

extern "C" {
void samsung_non_nasa_schedule_control_tx(NonNasaControlTx *state, uint32_t now, uint16_t delay_ms);
bool samsung_non_nasa_take_control_tx(NonNasaControlTx *state, uint32_t now);
NonNasaFrameResult samsung_non_nasa_decode(const uint8_t *data, size_t length, NonNasaWireRx *out);
void samsung_non_nasa_encode_control(const NonNasaWireControl *request, NonNasaWireFrame *out);
void samsung_non_nasa_encode_registration(NonNasaWireFrame *out);
uint8_t samsung_non_nasa_request_wind(uint8_t wind);
}
