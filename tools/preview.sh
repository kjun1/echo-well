#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")/.."
source tools/session.sh
kind=${1:?Usage: just preview KIND ID [ARG]}
id=${2:?Missing preview ID}
tools/godot --headless --path frontend --import
case "$kind" in
    encounter|ui)
        cargo build --release --locked --target-dir target
        export PLEATWAKE_CONTENT_DIR="$PWD/content"
        if [[ "$kind" == encounter ]]; then
            start_runtime target/release/pleatwake preview "$id" "${3:-migration}" 0
        else
            [[ "$id" == reward ]] || { echo 'Expected ui reward.' >&2; exit 2; }
            start_runtime target/release/pleatwake preview shoal migration 0 --reward
        fi ;;
    character|animation|music) ;;
    *) echo 'Choose character, animation, encounter, ui, or music.' >&2; exit 2 ;;
esac
if [[ ${PLEATWAKE_CAPTURE:-0} == 1 ]]; then
    # Godot movie mode supplies actual rendered frames and the mix, independent of playback speed.
    command -v ffmpeg >/dev/null
    tmp=$(mktemp -d)
    output="$PWD/target/previews"
    mkdir -p "$output"
    # IDs can be supplied on the CLI; do not interpret them as paths.
    stem=$(printf '%s-' "$@" | tr -c '[:alnum:]_-' '_')
    stem=${stem%-}
    if tools/godot --path frontend --write-movie "$tmp/take.avi" --fixed-fps 30 --quit-after 100 res://dev/preview.tscn -- "$@" &&
        ffmpeg -nostdin -v error -y -i "$tmp/take.avi" -c:v libx264 -pix_fmt yuv420p -c:a aac "$output/$stem.mp4" &&
        ffmpeg -nostdin -v error -y -ss 1 -i "$tmp/take.avi" -frames:v 1 "$output/$stem.png"; then
        rm -rf -- "$tmp"
        echo "Captured $output/$stem.{mp4,png}"
    else
        echo "Capture failed. Raw output: $tmp" >&2
        exit 1
    fi
else
    tools/godot --path frontend res://dev/preview.tscn -- "$@"
fi
