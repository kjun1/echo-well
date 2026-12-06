#!/usr/bin/env bash
# Bounce the two native scores; all synthesis, patterns, dynamics and stereo placement live in LMMS.
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
command -v ffmpeg >/dev/null
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
# Separate render settings: never rewrite the composer's own audio device or project paths.
mkdir "$tmp/work"
cat >"$tmp/settings.xml" <<CONFIG
<lmms version="1.2.2"><mixer audiodev="Dummy (no sound output)" mididev="Dummy (no MIDI support)" framesperaudiobuffer="256"/><paths workingdir="$tmp/work/"/></lmms>
CONFIG
render() {
    local input="$1" output="$2"
    shift 2
    local runner=()
    if [[ -z "${DISPLAY:-}" ]]; then runner=(xvfb-run -a); fi
    if ! "${runner[@]}" "$PWD/tools/author-app" lmms -c "$tmp/settings.xml" render "$PWD/$input" -s 44100 -x 1 "$@" -o "$output" >"$tmp/render.log" 2>&1; then
        cat "$tmp/render.log" >&2
        return 1
    fi
    [[ -s "$output" ]]
}
render authoring/music/crossgrain-air.mmp "$tmp/music.wav" -l
render authoring/sfx/loom-signals.mmp "$tmp/cues.wav"
mkdir -p frontend/assets/audio
ffmpeg -nostdin -v error -y -i "$tmp/music.wav" -map_metadata -1 -c:a libvorbis -q:a 5 "$tmp/battle.ogg"
# One named cue per 4/4 bar at 120 BPM. The short tails retain the instrument releases.
while read -r name bar duration; do
    ffmpeg -nostdin -v error -y -i "$tmp/cues.wav" -ss "$((bar * 2))" -t "$duration" -ac 1 -c:a pcm_s16le "$tmp/$name.wav"
done <authoring/sfx/cues.tsv
mv "$tmp/battle.ogg" frontend/assets/audio/
while read -r name _; do mv "$tmp/$name.wav" frontend/assets/audio/; done <authoring/sfx/cues.tsv
