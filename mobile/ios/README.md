# iOS

Proyek Xcode dihasilkan oleh [XcodeGen](https://github.com/yonaskolb/XcodeGen)
dari `project.yml`; `*.xcodeproj` tidak di-commit.

## Build di macOS

```sh
brew install xcodegen
rustup target add aarch64-apple-ios
cd mobile/ios
xcodegen generate
xcodebuild -project DeadPerimeter.xcodeproj \
  -scheme DeadPerimeter -sdk iphoneos -configuration Release \
  CODE_SIGNING_ALLOWED=NO build
```

`build_rust.sh` menjalankan `cargo build --release --target aarch64-apple-ios
-p dp_game --lib` lalu menyalin `libdp_game.a` ke `mobile/ios/build/`. Target
Xcode menautkannya lewat `-ldp_game`.

## Status

Scaffold ini belum diverifikasi di mesin Linux (tidak ada Xcode). Job `ios` di
`.github/workflows/ci.yml` menjalankan build yang sama di runner macOS dan
diaktifkan manual lewat `workflow_dispatch`.