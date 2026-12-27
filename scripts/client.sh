#!/bin/bash
# client.sh check|check-desktop|test|build: the changed Sunbird in client/. Needs Zig 0.17.1: set ZIG_EXE to its zig.exe.
# `build` puts phoenix.dll and its source into dist/. LEGALCORD_VERSION is the version it says it is.
source "$(dirname "$0")/env.sh"
[ -f "$ZIG_EXE" ] || { echo "Set ZIG_EXE to zig.exe from Zig 0.17.1 (docs/BUILDING.md)"; exit 1; }
export ZIG_EXE CARGO_TARGET_DIR="$BUILD/client-target" ZIG_GLOBAL_CACHE_DIR="$BUILD/zig-cache" ZIG_LOCAL_CACHE_DIR="$BUILD/zig-cache"
export CC_x86_64_pc_windows_gnu="$BUILD/zigcc/zigcc.exe" CXX_x86_64_pc_windows_gnu="$BUILD/zigcc/zigcxx.exe" AR_x86_64_pc_windows_gnu="$BUILD/zigcc/zigar.exe"
export SUNBIRD_VERSION="${LEGALCORD_VERSION:-$(date +%Y.%m.%d).0001-snow-phoenix}"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_OPT_LEVEL=2 CARGO_NET_GIT_FETCH_WITH_CLI=true
cd "$ROOT/client" || exit 1
J="-j ${J:-3}"
# The newest file of that name. Where Cargo puts it differs between versions.
newest() { find "$CARGO_TARGET_DIR/$1" -name "$2" -printf "%T@ %p\n" | sort -n | tail -1 | cut -d" " -f2-; }
case $1 in
  check) cargo check --release $J ;;
  check-desktop) cargo check --release $J -p phoenix-runtime-desktop --lib ;;
  test) cargo rustc --lib --profile test $J -p phoenix-runtime-desktop -- $LINK &&
        "$(newest debug "phoenix_runtime_desktop-*.exe")" ;;
  build) cargo rustc --release $J -p phoenix-loader --lib -- $LINK &&
        cp "$(newest release phoenix.dll)" "$ROOT/dist/phoenix.dll" &&
        tar --force-local -czf "$ROOT/dist/source.tar.gz" --exclude=target --exclude=node_modules --exclude=.git --exclude='*.pk8' --exclude='*.key' --exclude='*.p12' --exclude='*.pfx' --exclude=.env --exclude=session.json --exclude=accounts.json --exclude=debug-shell-token -C "$ROOT" --transform 's,^client,snow-phoenix-runtime,' client && ls -la "$ROOT/dist" ;;
  *) sed -n 2,3p "$0"; exit 1 ;;
esac
