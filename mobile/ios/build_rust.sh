#!/usr/bin/env bash
# Builds the Rust static library that the Xcode target links against.
set -euo pipefail

TARGET="${IOS_TARGETS:-aarch64-apple-ios}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

cargo build --release --target "$TARGET" -p dp_game --lib

mkdir -p mobile/ios/build
cp "target/$TARGET/release/libdp_game.a" mobile/ios/build/libdp_game.a