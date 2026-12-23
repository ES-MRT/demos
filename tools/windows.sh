#!/bin/sh
# usage: tools/windows.sh <name> [launch arguments] -> build/shots/<name>-<n>.png, every window of the app, popovers and menus too
cd "$(dirname "$0")/.." || exit 1
name=$1; shift; app="build/shot-$name.app"
rm -rf "$app"; mkdir -p "$app/Contents/MacOS" build/shots
cp "${BIN:-target/debug/bk-demo}" "$app/Contents/MacOS/bk-demo"; cp Info.plist "$app/Contents/"
codesign --force --sign - "$app" 2>/dev/null
"$app/Contents/MacOS/bk-demo" "$@" 2>"build/shots/$name.log" & pid=$!
sleep 4; n=0
for id in $(build/tools/winall $pid); do n=$((n + 1)); screencapture -x -o -l "$id" "build/shots/$name-$n.png" && echo "build/shots/$name-$n.png"; done
kill $pid; wait $pid 2>/dev/null; rm -rf "$app"
