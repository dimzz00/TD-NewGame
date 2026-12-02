# ADR 0001: Engine and mobile toolchain

- Status: Accepted
- Date: 2026-12-02

## Context

GDD 5.1 offers Bevy (recommended) or Macroquad. The project targets Android and
iOS, portrait, 60 FPS on 3 GB devices. The primary development machine runs
Linux, so iOS builds cannot be produced locally.

## Decision

1. **Bevy 0.20.1** as the presentation engine.
2. A **curated Bevy feature set** (`2d`, `ui`, `winit`, no audio/gamepad yet).
   `bevy_audio` needs ALSA headers and `bevy_gilrs` needs libudev on Linux; both
   are unnecessary for Phase 0 and can be re-enabled when F-12 lands. The
   feature list lives in the workspace `Cargo.toml`.
3. Android uses **cargo-ndk + Gradle** with `androidx.games` GameActivity
   (`android-game-activity` Bevy feature), matching Bevy's official example.
4. iOS uses **XcodeGen** (`mobile/ios/project.yml`) and is verified on a macOS
   CI runner. The Linux dev machine can check `dp_core`/`dp_domain`/
   `dp_application`/`dp_infra` for `aarch64-apple-ios`, but not `dp_game`:
   Bevy's `tracing-oslog` build script needs Apple SDK headers.
5. Domain and application crates stay engine-agnostic; only `dp_game` and
   `dp_ui_kit` depend on Bevy.

## Consequences

- Desktop builds work without system audio/udev development packages.
- Audio and gamepad support are temporarily unavailable; this is tracked as
  part of F-12 (P1) and does not affect Phase 0 acceptance.
- APK size and compile time are lower than a default-feature Bevy build.
- iOS compilation is checked locally, but linking/signing is CI-only.

## Alternatives considered

- **Macroquad**: smaller and faster to build, but no built-in ECS/UI stack and
  weaker mobile tooling; would shift UI work into custom code.
- **Bevy default features**: simplest manifest, but requires host packages the
  environment cannot install without elevated privileges and inflates the APK.