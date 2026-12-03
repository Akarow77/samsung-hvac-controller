#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
build=$(mktemp -d)
trap 'rm -rf "$build"' EXIT
cargo test --locked --manifest-path rust/samsung-wire/Cargo.toml --target-dir "$build/rust"
cargo build --locked --release --manifest-path rust/samsung-wire/Cargo.toml --target-dir "$build/rust"
for source in protocol protocol_nasa protocol_non_nasa util debug_mqtt log; do
  "${CXX:-c++}" -std=c++17 -include cstdint -Itests -c "components/samsung_ac/$source.cpp" -o "$build/$source.o"
done
for source in tests/main_*.cpp; do
  "${CXX:-c++}" -std=c++17 -include cstdint -Itests "$source" "$build"/*.o "$build/rust/release/libsamsung_wire.a" -o "$build/test"
  "$build/test"
  echo "PASS $source"
done
