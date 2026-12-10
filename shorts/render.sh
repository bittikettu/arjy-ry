#!/usr/bin/env sh
# Renders the shorts into out/<video>.mp4: all folders in videos/, or the ones named.
#   ./render.sh                 every video
#   ./render.sh esittely        one video
#   DRAFT=1 ./render.sh         half resolution, fast
set -eu
cd "$(dirname "$0")"

if [ "$#" -eq 0 ]; then
    set -- $(ls videos)
fi

cargo build --release --workspace

for video in "$@"; do
    echo "== $video -> out/$video.mp4"
    if [ -n "${DRAFT:-}" ]; then
        "./target/release/$video" render -o "out/$video.mp4" --draft
    else
        "./target/release/$video" render -o "out/$video.mp4"
    fi
done
