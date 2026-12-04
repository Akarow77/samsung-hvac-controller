// Two user commands in one scheduler tick must keep distinct NASA destinations.
#include "test_stuff.h"
#include "../components/samsung_ac/protocol_nasa.h"
#include <map>

static void test_message_boundaries() {
    const std::string captured = "32001280ff00200002c013f201420101186e5434";
    auto stream = hex_to_bytes(captured + captured);
    Packet packet;
    auto result = packet.decode(stream);
    assert(result.type == DecodeResultType::Processed && result.bytes == 20);
    assert(packet.messages.size() == 1 && packet.messages.front().value == 280);

    // The capture with a recalculated CRC but conflicting message counts.
    for (const auto *frame : {"32001280ff00200002c013f20042010118c40534",
                             "32001280ff00200002c013f20242010118808634"}) {
        auto inconsistent = hex_to_bytes(frame);
        result = packet.decode(inconsistent);
        assert(result.type == DecodeResultType::Discard && result.bytes == 20);
        assert(packet.messages.empty());
    }
}

int main() {
    test_message_boundaries();
    DebugTarget bus;
    auto *protocol = get_protocol("20.00.01");
    ProtocolRequest first, second;
    first.power = false;
    second.target_temp = 23;
    protocol->publish_request(&bus, "20.00.01", first);
    protocol->publish_request(&bus, "20.00.02", second);
    protocol->protocol_update(&bus);
    assert(bus.all_publish_data.size() == 2);
    std::map<std::string, MessageSet> messages;
    for (auto &hex : bus.all_publish_data) {
        auto data = hex_to_bytes(hex);
        Packet frame;
        assert(frame.decode(data).type == DecodeResultType::Processed);
        assert(frame.messages.size() == 1);
        assert(messages.emplace(frame.da.to_string(), frame.messages.front()).second);
    }
    const auto &power = messages.at("20.00.01");
    const auto &temp = messages.at("20.00.02");
    assert(power.messageNumber == MessageNumber::ENUM_in_operation_power && power.value == 0);
    assert(temp.messageNumber == MessageNumber::VAR_in_temp_target_f && temp.value == 230);

    bus.all_publish_data.clear();
    ProtocolRequest change;
    change.mode = Mode::Heat;
    protocol->publish_request(&bus, "20.00.02", change);
    protocol->protocol_update(&bus);
    assert(bus.all_publish_data.size() == 1);
    auto data = hex_to_bytes(bus.all_publish_data.front());
    Packet frame;
    assert(frame.decode(data).type == DecodeResultType::Processed);
    assert(frame.da.to_string() == "20.00.02");
    std::map<MessageNumber, int> requested;
    for (const auto &message : frame.messages)
        assert(requested.emplace(message.messageNumber, message.value).second);
    assert(requested.size() == 2);
    assert(requested.at(MessageNumber::ENUM_in_operation_mode) == static_cast<int>(Mode::Heat));
    assert(requested.at(MessageNumber::ENUM_in_operation_power) == 1);
}
