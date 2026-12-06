#!/usr/bin/env bash
set -euo pipefail
root=$(cd -- "$(dirname -- "$0")" && pwd)
source "$root/tools/session.sh"
if [[ -x "$root/bin/pleatwake-player" ]]; then
    start_runtime "$root/bin/pleatwake" serve 0
    "$root/bin/pleatwake-player" "$@"
else
    cd "$root"
    cargo build --release --locked --target-dir target
    tools/godot --headless --path frontend --import
    start_runtime "$root/target/release/pleatwake" serve 0
    tools/godot --path frontend "$@"
fi
