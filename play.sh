#!/usr/bin/env bash
# Launcher for both a source checkout and an unpacked Linux release.
set -euo pipefail
root="$(cd -- "$(dirname -- "$0")" && pwd)"
if [[ -x "$root/bin/pleatwake" ]]; then
    engine="$root/bin/pleatwake"
else
    (cd "$root" && cargo build --release --locked --target-dir "$root/target")
    engine="$root/target/release/pleatwake"
fi
if [[ -n "${GODOT:-}" ]]; then
    player="$GODOT"
elif [[ -x "$root/bin/godot" ]]; then
    player="$root/bin/godot"
elif command -v godot >/dev/null; then
    player=godot
elif command -v godot4 >/dev/null; then
    player=godot4
else
    player="${XDG_CACHE_HOME:-$HOME/.cache}/pleatwake-tools/4.5.1/Godot_v4.5.1-stable_linux.x86_64"
    [[ -x "$player" ]] || { echo "Godot 4.5.1 is required. Set GODOT to its executable path." >&2; exit 1; }
fi
address_file="$(mktemp)"
"$engine" serve 0 >"$address_file" &
server_pid=$!
cleanup() {
    kill "$server_pid" 2>/dev/null || true
    wait "$server_pid" 2>/dev/null || true
    rm -f -- "$address_file"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
for ((attempt=0; attempt<100; attempt++)); do
    [[ -s "$address_file" ]] && break
    kill -0 "$server_pid" 2>/dev/null || exit 1
    sleep 0.03
done
read -r PLEATWAKE_URL <"$address_file" || { echo "Runtime did not start" >&2; exit 1; }
export PLEATWAKE_URL
"$player" --path "$root/frontend" "$@"
