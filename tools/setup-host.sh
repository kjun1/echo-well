#!/usr/bin/env bash
# Optional official desktop applications; installed in the user's cache, not the repository.
set -euo pipefail
[[ "$(uname -sm)" == 'Linux x86_64' ]] || { echo 'For other platforms install from the upstream links in docs/production.md.' >&2; exit 1; }
cache="${XDG_CACHE_HOME:-$HOME/.cache}/pleatwake-tools"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
verified() { [[ -f "$1" ]] && echo "$2  $1" | sha256sum -c --status; }
fetch() {
    local url="$1" path="$2" hash="$3"
    verified "$path" "$hash" && return 0
    curl -fL --retry 3 "$url" -o "$tmp/download"
    verified "$tmp/download" "$hash" || { echo "Checksum failed: $url" >&2; return 1; }
    mkdir -p "$(dirname "$path")"
    mv "$tmp/download" "$path"
}
godot_root=https://github.com/godotengine/godot-builds/releases/download/4.5.1-stable
editor="$cache/4.5.1/Godot_v4.5.1-stable_linux.x86_64"
case "${1:-}" in
    player|export)
        if ! verified "$editor" db07cae7de644278a1884d4552bdf2bca3f5d30131b18faf3a0c4d730080b199; then
            fetch "$godot_root/Godot_v4.5.1-stable_linux.x86_64.zip" "$cache/4.5.1/godot.zip" 02ec53d1cc7dbb9cc6355393c61b9ab43d1244751a124f10248a4802830788cd
            unzip -o "$cache/4.5.1/godot.zip" -d "$cache/4.5.1"
        fi
        if [[ "$1" == export ]]; then
            templates="${XDG_DATA_HOME:-$HOME/.local/share}/godot/export_templates/4.5.1.stable"
            file="$templates/linux_release.x86_64"
            hash=54cc228405e5be61934192e3bc5461c91dcb4a3275578b29a869557a4322e79c
            if ! verified "$file" "$hash"; then
                fetch "$godot_root/Godot_v4.5.1-stable_export_templates.tpz" "$cache/4.5.1/export-templates.tpz" 1998af37f1387684e2c211cdb483daf492fc64dc6b12096bddcdca25b6910c86
                unzip -p "$cache/4.5.1/export-templates.tpz" templates/linux_release.x86_64 > "$tmp/template"
                verified "$tmp/template" "$hash"
                install -D -m 755 "$tmp/template" "$file"
            fi
        fi ;;
    authoring)
        for app in libresprite lmms; do
            if [[ "$app" == libresprite ]]; then
                version=1.3; url=https://github.com/LibreSprite/LibreSprite/releases/download/v1.3/libresprite-v1.3-linux-x86_64.AppImage
                hash=fd90bddda8135fe00f4a9a9c8c9ebd48f9b07e8782ab269be5c9efb1a851af30
            else
                version=1.2.2; url=https://github.com/LMMS/lmms/releases/download/v1.2.2/lmms-1.2.2-linux-x86_64.AppImage
                hash=6cdc45a0699b8cd85295c49bcac03fcce6f3d8ffd7da23d646d0cb4258869b76
            fi
            dir="$cache/$app-$version"
            fetch "$url" "$dir/$app.AppImage" "$hash"
            chmod +x "$dir/$app.AppImage"
            dest="$dir/squashfs-root"
            if [[ ! -x "$dest/AppRun" ]] || [[ "$(cat "$dest/.pleatwake-archive" 2>/dev/null || :)" != "$hash" ]]; then
                mkdir "$tmp/$app"
                (cd "$tmp/$app" && "$dir/$app.AppImage" --appimage-extract >/dev/null)
                printf '%s\n' "$hash" >"$tmp/$app/squashfs-root/.pleatwake-archive"
                if [[ -d "$dest" ]]; then
                    mv "$dest" "$tmp/previous-$app"
                    chmod -R u+rwX "$tmp/previous-$app"
                fi
                mv "$tmp/$app/squashfs-root" "$dest"
            fi
            echo "$dest/AppRun"
        done ;;
    *) echo 'Usage: setup-host.sh player | export | authoring' >&2; exit 2 ;;
esac
