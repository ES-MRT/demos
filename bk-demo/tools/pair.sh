#!/bin/sh
# usage: tools/pair.sh <page>... -> build/shots/pair.png, the Swift demo on the left and this one on the right, light then dark
cd "$(dirname "$0")/.." || exit 1
files=
for page; do for look in light dark; do
    tools/shot.sh "$page" "$look" >/dev/null &
    files="$files build/ref/$page-$look.png build/shots/$page-$look.png"
done; wait; done
build/tools/sheet "${OUT:-build/shots/pair.png}" 2 1000 $files
