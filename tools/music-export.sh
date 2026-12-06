#!/usr/bin/env bash
# Bounce both native sessions, preserving the score’s sampled instruments, notes and mix.
set -euo pipefail
root=$(cd -- "$(dirname -- "$0")/.." && pwd)
cd -- "$root"
command -v ffmpeg >/dev/null
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
# Separate render settings: never rewrite the composer's own audio device or project paths.
mkdir "$tmp/work"
cat >"$tmp/settings.xml" <<CONFIG
<lmms version="1.2.2"><mixer audiodev="Dummy (no sound output)" mididev="Dummy (no MIDI support)" framesperaudiobuffer="256"/><paths workingdir="$tmp/work/"/></lmms>
CONFIG
# LMMS 1.2.2 may finish a render even if an instrument source is missing.
# Fail early instead of publishing a silent lane or loading a machine-local bank.
python3 - <<'PY_CHECK'
from pathlib import Path
from xml.etree import ElementTree as ET

score = Path("authoring/music/pressure-map.mmp")
for tag in ("audiofileprocessor", "sf2player"):
    for patch in ET.parse(score).iter(tag):
        reference = Path(patch.get("src", ""))
        if reference.is_absolute() or ".." in reference.parts or reference.parts[:1] != ("samples",):
            raise SystemExit(f"{score}: expected a checkout-relative sample path, got {reference}")
        if not (score.parent / reference).is_file():
            raise SystemExit(f"Missing LMMS source: {score.parent / reference}")
PY_CHECK
render() {
    local input="$1" output="$2"
    shift 2
    local runner=()
    if [[ -z "${DISPLAY:-}" ]]; then runner=(xvfb-run -a); fi
    # AFP and SF2 Player fall back to the process directory, not the .mmp's location.
    local file="$root/$input"
    if ! (cd -- "$(dirname -- "$file")" && "${runner[@]}" "$root/tools/author-app" lmms \
        -c "$tmp/settings.xml" render "$file" -s 44100 -x 1 "$@" -o "$output") >"$tmp/render.log" 2>&1; then
        cat "$tmp/render.log" >&2
        return 1
    fi
    [[ -s "$output" ]]
}
render authoring/music/pressure-map.mmp "$tmp/music.wav" -l
render authoring/sfx/loom-signals.mmp "$tmp/cues.wav"
mkdir -p frontend/assets/audio
ffmpeg -nostdin -v error -y -i "$tmp/music.wav" -map_metadata -1 -c:a libvorbis -q:a 5 \
    -metadata title="Pressure Map" -metadata album="Pleatwake" -metadata artist="Pleatwake" \
    -metadata comment="$(cat authoring/music/samples/CREDITS.txt)" "$tmp/battle.ogg"
# One named cue per 4/4 bar at 120 BPM. The short tails retain the instrument releases.
while read -r name bar duration; do
    ffmpeg -nostdin -v error -y -i "$tmp/cues.wav" -ss "$((bar * 2))" -t "$duration" -ac 1 -c:a pcm_s16le "$tmp/$name.wav"
done <authoring/sfx/cues.tsv
mv "$tmp/battle.ogg" frontend/assets/audio/
while read -r name _; do mv "$tmp/$name.wav" frontend/assets/audio/; done <authoring/sfx/cues.tsv
