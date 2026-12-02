#!/usr/bin/env bash
# Builds the arm64 debug APK: Rust cdylib first, then the Gradle wrapper.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

NDK_VERSION="${NDK_VERSION:-27.1.12297006}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-${ANDROID_HOME:?ANDROID_HOME is not set}/ndk/$NDK_VERSION}"

if [[ -n "${JAVA_HOME:-}" ]]; then
  JAVA_MAJOR="$("$JAVA_HOME/bin/java" -version 2>&1 | awk -F'"' '/version/ {print $2}' | cut -d. -f1)"
  if [[ "${JAVA_MAJOR:-0}" -lt 17 ]]; then
    echo "error: JAVA_HOME points to Java $JAVA_MAJOR; Gradle needs 17+" >&2
    exit 1
  fi
fi

cargo ndk -P 26 -t arm64-v8a -o mobile/android/app/src/main/jniLibs build -p dp_game --lib

# Debug builds carry ~1.4 GB of DWARF data; strip it before packaging.
STRIP="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip"
"$STRIP" --strip-debug mobile/android/app/src/main/jniLibs/arm64-v8a/libdp_game.so

cd mobile/android
./gradlew --no-daemon assembleDebug