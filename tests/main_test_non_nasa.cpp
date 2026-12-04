// Regression: two addresses transmit full B0 states without copying the other unit's mode.
#include "test_stuff.h"
#include "../components/samsung_ac/protocol_non_nasa.h"
#include <map>

int main() {
    DebugTarget target;
    esphome::test_millis_value = 2000;
    // A is off in heat at 20 C; B is on in cool at 24 C.
    test_process_data("3200c8204b504e000110004ee234", target);
    assert(target.last_set_target_temperature_address == "00");
    test_process_data("3201c8204f4f4efd821c004e8a34", target);
    assert(target.last_set_target_temperature_address == "01");
    assert(target.last_set_target_temperature_value == 24);

    auto *protocol = get_protocol("00");
    ProtocolRequest a, b;
    a.power = true;
    b.target_temp = 26;
    protocol->publish_request(&target, "00", a);
    protocol->publish_request(&target, "01", b);
    protocol->protocol_update(&target);
    const auto queued_frames = target.all_publish_data.size();
    non_nasa_tx_delay_ms = 40;
    test_process_data("32c8d0c60100040100000000da34", target);
    protocol->protocol_update(&target);
    assert(target.all_publish_data.size() == queued_frames);

    esphome::test_millis_value += 39;
    test_process_data("32c8d0c60100040100000000da34", target);
    protocol->protocol_update(&target);
    assert(target.all_publish_data.size() == queued_frames);

    // The duplicate grant must not postpone the pending transmission.
    esphome::test_millis_value += 1;
    protocol->protocol_update(&target);
    assert(target.all_publish_data.size() == queued_frames + 2);
    non_nasa_tx_delay_ms = 0;

    std::map<int, std::vector<uint8_t>> frames;
    for (const auto &hex : target.all_publish_data) {
        auto data = hex_to_bytes(hex);
        if (data.size() == 14 && data[3] == 0xb0) {
            assert(frames.emplace(data[2], data).second);
        }
    }
    assert(frames.size() == 2);
    assert((frames.at(0)[6] & 31) == 20 && frames.at(0)[7] == 4);
    assert((frames.at(1)[6] & 31) == 26 && frames.at(1)[7] == 1);
    assert((frames.at(0)[8] & 0xf0) == 0xf0 && (frames.at(1)[8] & 0xf0) == 0xf0);

    // Queue a change, then simulate a bus which gives no grant for 31 seconds.
    test_process_data("3201c8204f4f4efd821c004e8a34", target);
    ProtocolRequest late;
    late.target_temp = 19;
    protocol->publish_request(&target, "01", late);
    protocol->protocol_update(&target);
    esphome::test_millis_value += 31000;
    target.all_publish_data.clear();
    test_process_data("32c8d0c60100040100000000da34", target);
    protocol->protocol_update(&target);
    for (const auto &hex : target.all_publish_data)
        assert(hex_to_bytes(hex).at(3) != 0xb0);

    // The mode select targets the reported address and turns it on.
    test_process_data("3200c8204b504e000110004ee234", target);
    assert(target.last_set_mode_address == "00" && target.last_set_mode_mode == Mode::Heat);
    ProtocolRequest change;
    change.mode = Mode::Dry;
    protocol->publish_request(&target, "00", change);
    protocol->protocol_update(&target);
    target.all_publish_data.clear();
    test_process_data("32c8d0c60100040100000000da34", target);
    protocol->protocol_update(&target);
    assert(target.all_publish_data.size() == 1);
    auto frame = hex_to_bytes(target.all_publish_data.front());
    assert(frame[2] == 0x00 && frame[3] == 0xb0);
    assert((frame[6] & 31) == 20 && frame[7] == 2 && frame[8] == 0xf4);
}
