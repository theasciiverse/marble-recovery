#!/bin/sh
# Records asciiverse/marble-recovery.cast, the catalog preview (100x30), with
# hub's castrec (../../hub): the autopilot in the Gulper Yard, on Bully Ridge
# (with a look at both pictures in the options) and through Spring Fever.
# Run from the repo after cargo build --release.
set -eu
hub=${HUB:-../../hub}
home=$(mktemp -d)
CAST_COLS=100 CAST_ROWS=30 HOME="$home" XDG_DATA_HOME="$home/data" \
  python3 "$hub/tools/castrec.py" asciiverse/marble-recovery.cast . \
  "w10;r3:n:0.001;w4;ko;w1;kright;w1.8;kright;w1.5;kesc;w0.4;kspace;w7;r3:n:0.001;w9;kq;w0.5" \
  -- target/release/marble-recovery --level 3 --demo
rm -rf "$home"
size=$(wc -c < asciiverse/marble-recovery.cast)
if [ "$size" -gt 26214400 ]; then
  echo "too big: $size bytes; Cloudflare Pages takes at most 25 MiB a file" >&2
  exit 1
fi
