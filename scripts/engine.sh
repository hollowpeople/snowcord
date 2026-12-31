#!/bin/bash
# engine.sh check|test|build [test names]: the engine in engine/, with its plugins. Needs Node with pnpm, and Zig 0.17.1: set ZIG_EXE to its zig.exe.
# `build` puts snowcord.dll and its source into dist/. `test` runs the engine's tests, a few at a time.
source "$(dirname "$0")/env.sh"
[ -f "$ZIG_EXE" ] || { echo "Set ZIG_EXE to zig.exe from Zig 0.17.1 (docs/BUILDING.md)"; exit 1; }
export ZIG_EXE CARGO_TARGET_DIR="$BUILD/engine-target" ZIG_GLOBAL_CACHE_DIR="$BUILD/zig-cache" ZIG_LOCAL_CACHE_DIR="$BUILD/zig-cache"
export CC_x86_64_pc_windows_gnu="$BUILD/zigcc/zigcc.exe" CXX_x86_64_pc_windows_gnu="$BUILD/zigcc/zigcxx.exe" AR_x86_64_pc_windows_gnu="$BUILD/zigcc/zigar.exe"
# The same for the paths that C code keeps of its own files.
CARGO_FOLDER="$(cygpath -w "${CARGO_HOME:-$HOME/.cargo}")"
export CFLAGS_x86_64_pc_windows_gnu="-ffile-prefix-map=$CARGO_FOLDER=cargo -ffile-prefix-map=$(cygpath -m "$CARGO_FOLDER")=cargo"
# aws-lc-sys builds through the short names that Windows gives folders, such as CARGO~1.
SHORT="$(cygpath -d "$CARGO_FOLDER")"
CFLAGS_x86_64_pc_windows_gnu+=" -ffile-prefix-map=$SHORT=cargo -ffile-prefix-map=${SHORT//\\//}=cargo"
export CXXFLAGS_x86_64_pc_windows_gnu="$CFLAGS_x86_64_pc_windows_gnu"
# Less optimizing than Equicord-2's own release, which takes far more time and memory.
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_OPT_LEVEL=2
# For every command, so that they share what they compiled.
CARGO_ENCODED_RUSTFLAGS+=$'\x1f-L\x1f'"native=$ROOT/tools/extralibs"
cd "$ROOT/engine/plugins" || exit 1
[ -d node_modules ] || pnpm install --frozen-lockfile || exit 1
if [ "$1" = check ]; then npx --no-install tsc -p tsconfig.json || exit 1; fi
# The engine carries what is in engine/dist/plugins, so that comes first.
node bundle.ts || exit 1
cd "$ROOT/engine" || exit 1
J="-j ${J:-3}"
case $1 in
  check) cargo check --release $J -p equicord-loader ;;
  test) shift
        cargo test --release $J -p equicord-loader --no-run --message-format=json-render-diagnostics | grep -o '"executable":"[^"]*"' | tail -1 | cut -d'"' -f4 | sed 's|\\\\|/|g' > "$BUILD/engine-test.txt"
        cd crates/equicord-loader && "$(cat "$BUILD/engine-test.txt")" --test-threads="${THREADS:-4}" "$@" ;;
  build) cargo rustc --release $J -p equicord-loader --lib -- $LINK && mkdir -p "$ROOT/dist" &&
        cp "$CARGO_TARGET_DIR/release/equicord.dll" "$ROOT/dist/snowcord.dll" &&
        tar --force-local --owner=snowcord:0 --group=snowcord:0 -czf "$ROOT/dist/source.tar.gz" --exclude=target --exclude=node_modules --exclude=.git --exclude=./engine/dist --exclude='*.pk8' --exclude='*.key' --exclude='*.p12' --exclude='*.pfx' --exclude=.env --exclude=session.json --exclude=accounts.json --exclude=debug-shell-token -C "$ROOT" --transform 's,^\./,snowcord/,' ./engine ./scripts ./tools ./LICENSE && ls -la "$ROOT/dist" ;;
  *) sed -n 2,3p "$0"; exit 1 ;;
esac
