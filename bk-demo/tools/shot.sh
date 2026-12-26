#!/bin/sh
# usage: tools/shot.sh <page> <light|dark> [seconds] [more launch arguments] -> build/shots/<page>-<look>.png
# Opens a copy of the debug build, waits, captures its window by number and closes it.
cd "$(dirname "$0")/.." || exit 1
page=$1; look=$2; wait=${3:-4}; [ $# -ge 3 ] && shift 3 || shift 2
mkdir -p build/shots; name=${NAME:-$page-$look}; app="build/shot-$name.app"
rm -rf "$app"; mkdir -p "$app/Contents/MacOS"
cp "${BIN:-target/debug/bk-demo}" "$app/Contents/MacOS/bk-demo"; cp Info.plist "$app/Contents/"
codesign --force --sign - "$app" 2>/dev/null
"$app/Contents/MacOS/bk-demo" -page "$page" -appearance "$look" "$@" 2>"build/shots/$name.log" & pid=$!
sleep "$wait"
id=$(build/tools/winid $pid | sort -n | head -1 | cut -d' ' -f1)
screencapture -x -o -l "$id" "build/shots/$name.png"
kill $pid; wait $pid 2>/dev/null; rm -rf "$app"; echo "build/shots/$name.png"
