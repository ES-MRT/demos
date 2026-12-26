#!/bin/sh
# Builds "build/BK Demo.app", signed ad hoc. Every product stays inside this folder.
set -eu
cd "$(dirname "$0")"
cargo build --release
app="build/BK Demo.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp Info.plist "$app/Contents/"
cp assets/AppIcon.icns "$app/Contents/Resources/"
cp target/release/bk-demo "$app/Contents/MacOS/"
codesign --force --sign - "$app"
echo "$PWD/$app"
