# Included by ESPHome after registering its ESP-IDF component.
if(NOT IDF_TARGET STREQUAL "esp32")
    message(FATAL_ERROR "The office gateway profiles support the classic ESP32.")
endif()

find_program(SAMSUNG_CARGO cargo REQUIRED)
set(wire_crate "${CMAKE_CURRENT_LIST_DIR}")
set(wire_target "xtensa-esp32-none-elf")
set(wire_build "${CMAKE_CURRENT_BINARY_DIR}/cargo")
set(wire_archive "${wire_build}/${wire_target}/release/libsamsung_wire.a")
add_custom_target(samsung_wire_build
    COMMAND "${SAMSUNG_CARGO}" +esp build --release --locked -Zbuild-std=core
            --target "${wire_target}" --target-dir "${wire_build}"
            --manifest-path "${wire_crate}/Cargo.toml"
    BYPRODUCTS "${wire_archive}"
    COMMENT "Building Samsung wire codecs for the ESP32"
    VERBATIM
)
add_dependencies(${COMPONENT_LIB} samsung_wire_build)
target_link_libraries(${COMPONENT_LIB} PUBLIC "${wire_archive}")
