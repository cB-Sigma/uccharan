#!/usr/bin/env bash
# Build the C library for Android and pack it the way an Android project
# takes it: jniLibs/<ABI>/libuccharan.so, lib/<ABI>/libuccharan.a and
# include/uccharan.h, in out/uccharan-android-<version>.zip.
#
#   ANDROID_NDK_HOME=/path/to/android-ndk tools/mobile/build-android.sh [version]
#
# Needs the NDK (r27 or later: 16 KB pages by default), Rust with the three
# Android targets (rustup target add aarch64-linux-android
# armv7-linux-androideabi x86_64-linux-android) and zip. English, Hindi and the
# Kokoro English data are compiled in, as in the desktop C library; the other
# word tables are loaded with uccharan_load_pack().
set -euo pipefail

cd "$(dirname "$0")/../.."
NDK="${ANDROID_NDK_HOME:-${ANDROID_NDK_LATEST_HOME:-}}"
[ -d "$NDK" ] || { echo "set ANDROID_NDK_HOME to the Android NDK" >&2; exit 1; }
VERSION="${1:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}"
API=24   # Android 7.0: the lowest level the current NDKs still build for by default
case "$(uname -s)" in
  Linux) host=linux-x86_64 ;;
  Darwin) host=darwin-x86_64 ;;
  *) host=windows-x86_64 ;;
esac
bin="$NDK/toolchains/llvm/prebuilt/$host/bin"

dir="uccharan-android-$VERSION"
rm -rf "$dir" && mkdir -p "$dir/include" out
for pair in aarch64-linux-android:arm64-v8a armv7-linux-androideabi:armeabi-v7a x86_64-linux-android:x86_64; do
  target="${pair%%:*}"; abi="${pair##*:}"
  clang="$target"; [ "$target" = armv7-linux-androideabi ] && clang=armv7a-linux-androideabi
  var="$(echo "$target" | tr 'a-z-' 'A-Z_')"
  export "CARGO_TARGET_${var}_LINKER=$bin/${clang}${API}-clang"
  export "CARGO_TARGET_${var}_AR=$bin/llvm-ar"
  # 16 KB pages (required by Google Play for Android 15 and later) whatever the NDK's default.
  export "CARGO_TARGET_${var}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-soname,libuccharan.so"
  cargo build --release --locked -p uccharan-capi --target "$target"
  mkdir -p "$dir/jniLibs/$abi" "$dir/lib/$abi"
  cp "target/$target/release/libuccharan.so" "$dir/jniLibs/$abi/"
  cp "target/$target/release/libuccharan.a" "$dir/lib/$abi/"
  "$bin/llvm-strip" --strip-unneeded "$dir/jniLibs/$abi/libuccharan.so"
done
cp crates/uccharan-capi/include/uccharan.h "$dir/include/"
cp LICENSE NOTICE DATA_LICENSES.md "$dir/"
rm -f "out/$dir.zip"
zip -q -r "out/$dir.zip" "$dir"
ls -l "out/$dir.zip"
