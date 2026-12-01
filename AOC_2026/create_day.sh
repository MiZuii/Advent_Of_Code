#!/bin/bash

if [ $# == 1 ]; then
    day_dir="$1"
else
    day_dir="day$(date +%d)"
fi

if [ -d "$day_dir" ]; then
    echo "directory \"$day_dir\" exists"
    exit 1
fi

mkdir $day_dir
cd $day_dir
cargo init
touch input.txt
rm src/main.rs
mkdir src/bin
cp ../template.rs src/bin/part1.rs
cp ../template.rs src/bin/part2.rs