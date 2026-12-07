# List the production tasks.
default:
    @just --list

# Headless Rust development. No creative desktop applications required.
setup:
    rustup show active-toolchain
    cargo fetch --locked

doctor:
    @tools/doctor.sh

setup-player:
    tools/setup-host.sh player

setup-authoring:
    tools/setup-host.sh authoring

setup-export:
    tools/setup-host.sh export

build:
    cargo build --release --locked

check:
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets -- -D warnings
    cargo test --locked
    cargo run --locked -- validate-content content

play:
    ./play.sh

art-export:
    tools/art-export.sh
    python3 frontend/dev/import_frames.py

# Open a layered character document in the same tool used by the exporter.
[positional-arguments]
edit-art actor:
    tools/author-app libresprite "authoring/art/$1.ase"

edit-music:
    cd authoring/music && ../../tools/author-app lmms pressure-map.mmp

edit-sfx:
    tools/author-app lmms authoring/sfx/loom-signals.mmp

music-export:
    tools/music-export.sh

# Render only the named cues; preserve the backing and every unselected one-shot.
[positional-arguments]
sfx-export +ids:
    tools/music-export.sh --sfx "$@"

asset-export: art-export music-export

editor:
    tools/godot --editor --path frontend

[positional-arguments]
preview kind id *args:
    tools/preview.sh "$@"

# Capture a real preview as a short MP4 with sound and a still frame.
[positional-arguments]
capture kind id *args:
    PLEATWAKE_CAPTURE=1 tools/preview.sh "$@"

# Exercise the real editor scene using inputs, not a product debug mode.
scene-check:
    #!/usr/bin/env bash
    set -euo pipefail
    profile=$(mktemp -d)
    trap 'rm -rf -- "$profile"' EXIT
    export XDG_DATA_HOME="$profile/data" XDG_CONFIG_HOME="$profile/config" PLEATWAKE_TEST_PROFILE=1
    tools/godot --headless --path frontend --import
    PLEATWAKE_CONTENT_DIR="$PWD/content" cargo run --quiet --locked -- presentation > "$profile/presentation.json"
    tools/godot --headless --path frontend --script res://dev/check_assets.gd -- "$profile/presentation.json"
    ./play.sh --display-driver x11 --audio-driver Dummy --script res://dev/ui_smoke.gd

package:
    scripts/package-linux.sh
