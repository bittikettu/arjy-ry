#!/usr/bin/env sh
# Renders everything into out/: each video in videos/ to out/<name>.mp4 and each printed
# page in prints/ to out/<name>.png (300 dpi). With names, only those.
#   ./render.sh                 everything
#   ./render.sh esittely esite  the ones named
#   DRAFT=1 ./render.sh         videos at half resolution, fast
set -eu
cd "$(dirname "$0")"

if [ "$#" -eq 0 ]; then
    set -- $(ls videos) $(ls prints)
fi

cargo build --release --workspace

for name in "$@"; do
    if [ -d "prints/$name" ]; then
        # A page is the first and only frame, written full size.
        echo "== $name -> out/$name.png"
        "./target/release/$name" frame 0 -o "out/$name"
        mv "out/$name/0.png" "out/$name.png"
        rmdir "out/$name"
    elif [ -n "${DRAFT:-}" ]; then
        echo "== $name -> out/$name.mp4"
        "./target/release/$name" render -o "out/$name.mp4" --draft
    else
        echo "== $name -> out/$name.mp4"
        "./target/release/$name" render -o "out/$name.mp4"
    fi
done
