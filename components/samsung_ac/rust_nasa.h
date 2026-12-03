#pragma once
#include <cstddef>
#include <cstdint>

extern "C" {
struct NasaWireMessage {
    int32_t value;
    uint16_t number;
    uint16_t size;
};
static_assert(sizeof(NasaWireMessage) == 8 && offsetof(NasaWireMessage, value) == 0 &&
              offsetof(NasaWireMessage, number) == 4 && offsetof(NasaWireMessage, size) == 6);

// Returns 0 for an incomplete frame, length on success and -discard_length on error.
int16_t samsung_nasa_frame_length(const uint8_t *data, size_t len);
bool samsung_nasa_finish_frame(uint8_t *data, size_t len);
bool samsung_nasa_decode_message(const uint8_t *data, size_t len, uint8_t count, NasaWireMessage *out);
size_t samsung_nasa_encode_message(uint8_t *out, size_t capacity, uint16_t number, uint32_t value,
                                   const uint8_t *payload, uint8_t payload_len);
}
