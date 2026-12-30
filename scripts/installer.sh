#!/bin/bash
# installer.sh check|test|build|launcher|test-launcher|preview-launcher|preview-installer: the installer. `build` puts it in dist/.
source "$(dirname "$0")/env.sh"
cd "$ROOT" || exit 1
J="-j ${J:-3}"
case $1 in
  check) cargo check -q $J -p legalcord-installer ;;
  test) CARGO_TARGET_DIR="$BUILD/target-test" CARGO_PROFILE_WINDOW_PANIC=unwind CARGO_PROFILE_WINDOW_OPT_LEVEL=1 \
          cargo rustc -q --profile window $J -p legalcord-installer --bin legalcord-installer -- --test $LINK &&
        "$BUILD/target-test/window/legalcord-installer.exe" ;;
  launcher|preview-launcher|preview-installer)
        FEATURES=launcher
        OUTPUT="dist/Snowcord Launcher.exe"
        if [ "$1" = preview-launcher ]; then
          FEATURES=launcher,installer-preview
          mkdir -p "$ROOT/.build/aesthetics"
          OUTPUT="$ROOT/.build/aesthetics/Snowcord.Launcher.Preview.exe"
        fi
        if [ "$1" = preview-installer ]; then
          FEATURES=installer-preview
          mkdir -p "$ROOT/.build/aesthetics"
          OUTPUT="$ROOT/.build/aesthetics/Snowcord.Installer.Preview.exe"
        fi
        cargo rustc -q --profile window $J -p legalcord-installer --bin legalcord-installer --features "$FEATURES" -- $LINK &&
        cp "$CARGO_TARGET_DIR/window/legalcord-installer.exe" "$OUTPUT" ;;
  test-launcher) CARGO_TARGET_DIR="$BUILD/target-test" CARGO_PROFILE_WINDOW_PANIC=unwind CARGO_PROFILE_WINDOW_OPT_LEVEL=1 \
          cargo rustc -q --profile window $J -p legalcord-installer --bin legalcord-installer --features launcher -- --test $LINK &&
        "$BUILD/target-test/window/legalcord-installer.exe" ;;
  build) cargo rustc -q --profile window $J -p legalcord-installer --bin legalcord-installer --features launcher -- $LINK &&
        cp "$CARGO_TARGET_DIR/window/legalcord-installer.exe" "dist/Snowcord Launcher.exe" &&
        cargo rustc --features bundle-launcher -q --profile window $J -p legalcord-installer --bin legalcord-installer -- $LINK &&
        cp "$CARGO_TARGET_DIR/window/legalcord-installer.exe" "dist/Snowcord Installer.exe" && ls -la dist ;;
  *) sed -n 2p "$0"; exit 1 ;;
esac
