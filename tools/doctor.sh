#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")/.."
expected_just=$(awk -F'"' '/^just = /{print $2}' mise.toml)
expected_rust=$(awk -F'"' '/^channel = /{print $2}' rust-toolchain.toml)
mise --version
for tool in just rustc cargo; do
    expected=$expected_rust
    if [[ "$tool" == just ]]; then expected=$expected_just; fi
    actual=$("$tool" --version)
    echo "$actual"
    if [[ "$actual" != "$tool $expected" && "$actual" != "$tool $expected "* ]]; then
        echo "Expected $tool $expected; use the pinned toolchain before running checks." >&2
        exit 1
    fi
done
for cmd in rustfmt cargo-clippy; do command -v "$cmd" >/dev/null || { echo "Missing $cmd" >&2; exit 1; }; done
printf 'Headless tools: ready\n'
status=0
if version=$(tools/godot --version 2>/dev/null); then
    echo "Godot: $version"
    if [[ "$version" != 4.5.1.stable.* ]]; then
        echo 'Expected Godot 4.5.1; use just setup-player or set GODOT.' >&2
        status=1
    fi
else
    echo 'Godot editor: optional, unavailable; just setup-player'
fi
for spec in 'libresprite:LibreSprite:1.3' 'lmms:LMMS:1.2.2'; do
    IFS=: read -r tool label expected <<< "$spec"
    if output=$(QT_QPA_PLATFORM=offscreen tools/author-app "$tool" --version 2>&1); then
        version=$(awk -v label="$label" '$1 == label {print $2; exit}' <<< "$output")
        echo "$label: ${version:-unknown}"
        if [[ "$version" != "$expected" ]]; then
            echo "Expected $label $expected; use just setup-authoring or set ${tool^^}." >&2
            status=1
        fi
    else
        echo "$label: optional, unavailable; just setup-authoring"
    fi
done
if command -v ffmpeg >/dev/null; then ffmpeg -version | sed -n '1p'; else echo 'FFmpeg: required only for sound export'; fi
if [[ -f "${XDG_DATA_HOME:-$HOME/.local/share}/godot/export_templates/4.5.1.stable/linux_release.x86_64" ]]; then echo 'Linux release template: installed'; else echo 'Release template: just setup-export'; fi
exit "$status"
