#!/bin/sh
# Builds "build/Swift Demo.app", signed ad hoc. Every product stays inside this folder.
set -eu
cd "$(dirname "$0")"
swift build -c release --cache-path .build/cache
app="build/Swift Demo.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp Info.plist "$app/Contents/"
cp Resources/AppIcon.icns "$app/Contents/Resources/"
cp .build/release/SwiftDemo "$app/Contents/MacOS/"
codesign --force --sign - "$app"
echo "$PWD/$app"
