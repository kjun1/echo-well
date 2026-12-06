#!/usr/bin/env bash
# Export the editor's authored cels, tags and timings. Godot never needs LibreSprite.
set -euo pipefail
root="$(cd -- "$(dirname -- "$0")/.." && pwd)"
stage="$(mktemp -d)"
trap 'rm -rf -- "$stage"' EXIT
cd -- "$stage"
for actor in neri kite_mite hem_heron long_mantle; do
    "$root/tools/author-app" libresprite --batch --list-tags --list-layers --format json-array \
        --sheet-type rows --sheet-width 512 --sheet "$actor.png" --data "$actor.json" \
        --filename-format '{title}-{tag}-{frame}' "$root/authoring/art/$actor.ase"
    test -s "$actor.png"
    test -s "$actor.json"
done
mkdir -p "$root/frontend/assets/art"
for asset in *.png *.json; do
    install -m 644 -- "$asset" "$root/frontend/assets/art/$asset"
done
