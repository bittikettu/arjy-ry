#!/usr/bin/env sh
# Usage: create-book-pdf.sh [YYYY-MM-DD | all [YYYY] | path/to/document.adoc]
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$ROOT"
TARGET=${1:-all}
YEAR=${2:-}
IMAGE=$(sed -n 's/^container=//p' container.conf | tr -d '\r')
if [ -z "$IMAGE" ]; then
    echo "Missing container= image in container.conf" >&2
    exit 1
fi
usage() { echo "Usage: $0 [YYYY-MM-DD | all [YYYY] | path/to/document.adoc]" >&2; exit 1; }
case "$TARGET" in
    all)
        if [ -z "$YEAR" ]; then
            for directory in meetings/[0-9][0-9][0-9][0-9]; do
                [ ! -d "$directory" ] || YEAR=${directory##*/}
            done
        fi
        case "$YEAR" in [0-9][0-9][0-9][0-9]) ;; *) usage ;; esac
        SOURCE="meetings/$YEAR/[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]*.adoc" ;;
    [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9])
        SOURCE="meetings/${TARGET%%-*}/$TARGET*.adoc" ;;
    *.adoc)
        SOURCE=$TARGET ;;
    *) usage ;;
esac
# Expand only the selected, fixed-format path; pass individual sources to Docker.
set -- $SOURCE
if [ ! -f "$1" ]; then
    echo "No documents match $SOURCE" >&2
    exit 1
fi
if ! docker image inspect "$IMAGE" >/dev/null 2>&1; then
    echo "Building Docker image $IMAGE" >&2
    docker build -t "$IMAGE" "$ROOT"
fi
sh "$ROOT/getrevision.sh"
mkdir -p build
docker run --rm --volume "$ROOT:/documents:ro" --volume "$ROOT/build:/output" \
    --workdir /documents "$IMAGE" asciidoctor-pdf --failure-level ERROR \
    -r asciidoctor-mathematical -r asciidoctor-diagram \
    -a source-highlighter=pygments -a allow-uri-read -a mermaid \
    -D /output "$@"
