#!/usr/bin/env bash
# Build the C library for iOS as Uccharan.xcframework (a static library for
# devices and one for the simulator on Apple silicon and Intel Macs, with
# uccharan.h and a module map, so Swift can `import Uccharan`), packed as
# out/uccharan-ios-<version>.zip.
#
#   tools/mobile/build-ios.sh [version]
#
# Needs macOS with Xcode (lipo, xcodebuild) and Rust with the three iOS
# targets (rustup target add aarch64-apple-ios aarch64-apple-ios-sim
# x86_64-apple-ios). With LIBS_ONLY=1 it stops after compiling the three
# static libraries, which works on any machine. English, Hindi and the Kokoro
# English data are compiled in; the other word tables are loaded with
# uccharan_load_pack().
set -euo pipefail

cd "$(dirname "$0")/../.."
VERSION="${1:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}"
export IPHONEOS_DEPLOYMENT_TARGET="${IPHONEOS_DEPLOYMENT_TARGET:-13.0}"
for target in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios; do
  cargo rustc --release --locked -p uccharan-capi --target "$target" --lib --crate-type staticlib
done
[ "${LIBS_ONLY:-}" = 1 ] && exit 0

work="target/ios-xcframework"
dir="uccharan-ios-$VERSION"
rm -rf "$work" "$dir" && mkdir -p "$work/include" "$work/sim" "$dir" out
cp crates/uccharan-capi/include/uccharan.h "$work/include/"
printf 'module Uccharan {\n    header "uccharan.h"\n    export *\n}\n' > "$work/include/module.modulemap"
lipo -create target/aarch64-apple-ios-sim/release/libuccharan.a target/x86_64-apple-ios/release/libuccharan.a \
  -output "$work/sim/libuccharan.a"
xcodebuild -create-xcframework \
  -library target/aarch64-apple-ios/release/libuccharan.a -headers "$work/include" \
  -library "$work/sim/libuccharan.a" -headers "$work/include" \
  -output "$dir/Uccharan.xcframework"
cp LICENSE NOTICE DATA_LICENSES.md "$dir/"
rm -f "out/$dir.zip"
zip -q -r -y "out/$dir.zip" "$dir"
ls -l "out/$dir.zip"
