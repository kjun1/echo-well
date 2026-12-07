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
launch_player() {
    timeout 45 "$pkg/play.sh" --display-driver x11 --audio-driver Dummy --max-fps 45 >>"$log" 2>&1 &
    launcher=$!
    window=$(timeout 15 xdotool search --sync --onlyvisible --name '^Pleatwake$' | head -1)
    xdotool windowfocus --sync "$window"
}

cleanup() {
    local status=$?
    kill "$launcher" 2>/dev/null || true
    wait "$launcher" 2>/dev/null || true
    if (( status != 0 )); then cat "$log" >&2; fi
    rm -rf -- "$tmp"
}
trap cleanup EXIT
launch_player
# A new preferences file is observable proof that the game (not its splash) accepts input.
prefs="$XDG_DATA_HOME/godot/app_userdata/Pleatwake/preferences.cfg"
for ((try=0; try<30; try++)); do
    xdotool key m
    sleep .12
    [[ -f "$prefs" ]] && break
done
grep -Eq '^muted=(true|false)$' "$prefs"
# Take the public route through the title, crew picker and chart, not a debug scene.
# The title is responsive before its content handshake completes. New is
# idempotent on the picker; allow the connection to settle before confirming.
xdotool key --repeat 10 --delay 160 n
xdotool key 1
sleep .15
xdotool key Return
save="$XDG_DATA_HOME/godot/app_userdata/Pleatwake/journey.save"
for ((try=0; try<50; try++)); do
    [[ -s "$save" ]] && break
    sleep .12
done
test -s "$save"
# The lee chart opens at an outfitter; the windward chart opens at a fight.
run_id=$(jq -c '{op:"load",checkpoint}' "$save" |
    "$pkg/bin/pleatwake" stdio | jq -er '.snapshot.run_id')
if [[ $run_id == lee_passage ]]; then
    xdotool key 1 Return
    sleep .4
    xdotool key 4
    sleep .4
fi
xdotool key 1
sleep .15
xdotool key Return
sleep .45
xdotool key Left
sleep .16
xdotool key space
sleep .35
xdotool key p
sleep .2
xdotool key s
for ((try=0; try<40; try++)); do
    if [[ -s "$save" ]] && jq -c '{op:"load",checkpoint}' "$save" |
        "$pkg/bin/pleatwake" stdio | jq -e '.ok and .snapshot.phase=="playing" and .snapshot.placed>=1' >/dev/null; then
        break
    fi
    sleep .12
done
(( try < 40 )) || { echo 'No resumable in-battle checkpoint after the first lock.' >&2; exit 1; }
# Exercise exit and continue across independent player AND Rust processes.
sleep .4
xdotool key q
wait "$launcher"
launch_player
sleep .6
xdotool key --repeat 10 --delay 160 c
sleep .3
xdotool key Return
sleep .3
import -window "$window" -depth 8 "$tmp/game.png"
# Each quarter of this battle layout contains distinct scenery or UI. If binary scene
# conversion drops the HUD anchors, several quarters contain only the flat clear color.
if command -v magick >/dev/null; then image_tool=magick; else image_tool=convert; fi
"$image_tool" "$tmp/game.png" -resize '160x90!' -crop '2x2@' +repage -colorspace Gray \
    -format '%[fx:standard_deviation]\n' info: |
    awk '$1 < 0.015 {blank=1} END {if (NR!=4 || blank) {print "Blank quadrant in exported game window." > "/dev/stderr"; exit 1}}'
if [[ $# -eq 2 ]]; then cp -- "$tmp/game.png" "$2"; fi
xdotool key space
sleep .35
xdotool key p
sleep .2
xdotool key s
sleep .6
xdotool key q
wait "$launcher"
jq -c '{op:"load",checkpoint}' "$save" |
    "$pkg/bin/pleatwake" stdio | jq -e '.ok and .snapshot.phase=="playing" and .snapshot.placed>=2' >/dev/null
if grep -Ei 'SCRIPT ERROR|Failed (to load|loading) resource|Could not load|Error loading:|Parse Error|Missing rig' "$log"; then
    echo "The exported game reported a runtime resource or script failure." >&2
    exit 1
fi
echo "Exported player entered combat through the chart, stored a valid post-lock save, continued, and exited."
