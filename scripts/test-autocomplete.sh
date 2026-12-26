#!/bin/bash
# Runs the real native autocomplete module against an isolated host, with no Discord or signing keys.
source "$(dirname "$0")/env.sh"
cd "$ROOT" || exit 1
rustc --edition 2024 --test harness/native-autocomplete.rs -o "$BUILD/native-autocomplete-tests.exe" $LINK || exit 1
"$BUILD/native-autocomplete-tests.exe" || exit 1
cargo test --offline -q -p command-core
