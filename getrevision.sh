#!/usr/bin/env sh
# Write git version attributes to version.adoc (included by header/common.adoc).
# Usage: getrevision.sh [output]   (default: version.adoc in the repository root)
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
OUT=${1:-$ROOT/version.adoc}
if git -C "$ROOT" rev-parse --verify -q HEAD >/dev/null 2>&1; then
    VERSION=$(git -C "$ROOT" describe --tags --always --abbrev=7)
    # Untracked documents count as dirty: a PDF of an uncommitted file is not traceable.
    if [ -n "$(git -C "$ROOT" status --porcelain)" ]; then VERSION="$VERSION-dirty"; fi
    COMMIT=$(git -C "$ROOT" rev-parse --short=7 HEAD)
    DATE=$(git -C "$ROOT" log -1 --format=%cs)
    BRANCH=$(git -C "$ROOT" rev-parse --abbrev-ref HEAD)
else
    VERSION=tuntematon COMMIT=tuntematon DATE=tuntematon BRANCH=tuntematon
fi
CONTENT=$(printf ':git-version: %s\n:git-commit: %s\n:git-date: %s\n:git-branch: %s' \
    "$VERSION" "$COMMIT" "$DATE" "$BRANCH")
# Rewrite only on change, so build tools do not rerender needlessly.
if [ ! -f "$OUT" ] || [ "$(cat "$OUT")" != "$CONTENT" ]; then
    printf '%s\n' "$CONTENT" > "$OUT"
fi
case "$VERSION" in *-dirty) echo "Warning: uncommitted changes, documents are marked $VERSION" >&2 ;; esac
