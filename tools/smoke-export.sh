#!/usr/bin/env bash
# Exercise the actual shipped window; run under a fresh Xvfb display, not a user session.
set -euo pipefail
if [[ $# -lt 1 || $# -gt 2 ]]; then
    echo "Usage: xvfb-run -a tools/smoke-export.sh UNPACKED_ROOT [SCREENSHOT.png]" >&2
    exit 2
fi
pkg=$(realpath -- "$1")
test -x "$pkg/bin/pleatwake-player"
test -s "$pkg/bin/pleatwake-player.pck"
tmp=$(mktemp -d)
export XDG_DATA_HOME="$tmp/data" XDG_CONFIG_HOME="$tmp/config" XDG_CACHE_HOME="$tmp/cache"
export LIBGL_ALWAYS_SOFTWARE=1
unset PLEATWAKE_CONTENT_DIR
log="$tmp/player.log"
timeout 45 "$pkg/play.sh" --display-driver x11 --audio-driver Dummy --max-fps 45 --quit-after 280 >"$log" 2>&1 &
launcher=$!
cleanup() {
    local status=$?
    kill "$launcher" 2>/dev/null || true
    wait "$launcher" 2>/dev/null || true
    if (( status != 0 )); then cat "$log" >&2; fi
    rm -rf -- "$tmp"
}
trap cleanup EXIT
window=$(timeout 15 xdotool search --sync --onlyvisible --name '^Pleatwake$' | head -1)
xdotool windowfocus --sync "$window"
# A new preferences file is observable proof that the game (not its splash) accepts input.
prefs="$XDG_DATA_HOME/godot/app_userdata/Pleatwake/preferences.cfg"
for ((try=0; try<30; try++)); do
    xdotool key m
    sleep .12
    [[ -f "$prefs" ]] && break
done
grep -Eq '^muted=(true|false)$' "$prefs"
sleep .45
xdotool key Return
sleep .35
xdotool key Left
sleep .16
xdotool key space
sleep .3
xdotool key space
sleep .4
import -window "$window" -depth 8 "$tmp/game.png"
# Each quarter of this battle layout contains distinct scenery or UI. If binary scene
# conversion drops the HUD anchors, several quarters contain only the flat clear color.
if command -v magick >/dev/null; then image_tool=magick; else image_tool=convert; fi
"$image_tool" "$tmp/game.png" -resize '160x90!' -crop '2x2@' +repage -colorspace Gray \
    -format '%[fx:standard_deviation]\n' info: |
    awk '$1 < 0.015 {blank=1} END {if (NR!=4 || blank) {print "Blank quadrant in exported game window." > "/dev/stderr"; exit 1}}'
if [[ $# -eq 2 ]]; then cp -- "$tmp/game.png" "$2"; fi
xdotool key p
sleep .15
xdotool key p
wait "$launcher"
if grep -Ei 'SCRIPT ERROR|Failed (to load|loading) resource|Could not load|Error loading:|Parse Error|Missing rig' "$log"; then
    echo "The exported game reported a runtime resource or script failure." >&2
    exit 1
fi
echo "Exported window accepted controls, displayed the battle layout, and exited."
