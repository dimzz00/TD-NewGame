# Dead Perimeter

Tower defense zombie survival dengan mekanik incremental untuk Android dan iOS.
Rust, offline-first, portrait.

## Struktur

```
crates/
  dp_core/        utilitas generik (BigNum, timer, event bus, grid, RNG, clock)
  dp_domain/      aturan game murni; tanpa Bevy/SQLite/platform
  dp_application/ use case dan orkestrasi
  dp_infra/       adapter SQLite, loader RON, clock, RNG
  dp_ui_kit/      komponen UI reusable + Theme
  dp_game/        adapter Bevy dan entry point
  dp_balance_sim/ CLI simulator balancing (headless)
data/             konten RON (tower, zombie, wave, generator, riset)
assets/           sprite, audio, font
mobile/           wrapper Gradle (Android) dan XcodeGen (iOS)
docs/             GDD dan ADR
```

## Prasyarat

- Rust 1.99.1 (dipin di `rust-toolchain.toml`)
- Android: SDK + NDK 27.1.12297006, JDK 17 (`JAVA_HOME` harus menunjuk ke JDK 17), `cargo-ndk`
- iOS: macOS + Xcode + XcodeGen (hanya untuk build iOS)

## Perintah

```sh
cargo run -p dp_game          # jalankan di desktop
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo llvm-cov -p dp_core --summary-only   # cek cakupan (target >80%)
```

`dp_core` (Fase 1) menyediakan: `big_num`, `timer`, `event_bus`,
`state_machine`, `pool`, `grid` (A*), `math`, `rng`, `clock`, `error`, dan
`locale`.

`dp_domain` (Fase 2) menyediakan konten RON, ekonomi, tower/zombie/wave,
skill aktif, dan simulasi battle fixed-timestep.

### Simulator balancing

```sh
cargo run -p dp_balance_sim -- --stage 1-1 --seeds 20
cargo run -p dp_balance_sim --example debug_stage -- 3
```

Simulator memuat `data/`, menjalankan stage dengan auto-pilot, lalu mencetak
win rate, wave tercapai, kill, scrap, dan sisa HP base.

### Android

```sh
cargo install cargo-ndk
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.1.12297006"
./scripts/build_android.sh   # builds cdylib + APK
adb install -r mobile/android/app/build/outputs/apk/debug/app-debug.apk
```

### iOS

Lihat `mobile/ios/README.md`. Build iOS diverifikasi lewat CI macOS karena
lingkungan pengembangan utama berbasis Linux.

## Dokumen

- `docs/GDD.md` - sumber kebenaran desain.
- `docs/adr/` - keputusan arsitektur.