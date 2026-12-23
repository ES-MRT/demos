#!/bin/zsh
# usage: tools/all.sh [out dir] -> one sheet per page, the Swift demo on the left, light over dark
cd ${0:h}/..
out=${1:-build/shots/all}; mkdir -p $out
pages=(${(f)"$(grep -o '^            "[a-zA-Z]*" => Self' src/page.rs | cut -d'"' -f2 | awk '!seen[$0]++')"})
i=0
for p in $pages; do
    [ -f build/ref/$p-light.png ] || continue
    OUT=$out/$p.png tools/pair.sh $p &
    (( ++i % 3 )) || wait
done; wait
