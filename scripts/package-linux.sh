#!/usr/bin/env bash
# 公式 Godot を内包し、Rust も Godot も未導入の Linux デスクトップで起動できる形にする。
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
[[ "$(uname -sm)" == 'Linux x86_64' ]] || { echo 'Linux x86_64 required' >&2; exit 1; }
cargo build --release --locked --target-dir target
cache="${XDG_CACHE_HOME:-$HOME/.cache}/echo-well-tools/4.5.1"
mkdir -p "$cache" dist
stage="$(mktemp -d)"
trap 'rm -rf -- "$stage"' EXIT
name='echo-well-1.0.0-linux-x86_64'
pkg="$stage/$name"
mkdir -p "$pkg/bin" "$pkg/licenses" "$pkg/frontend" "$pkg/scenarios"
zip_path="$cache/godot.zip"
if [[ ! -f "$zip_path" ]]; then
    curl -fL --retry 2 https://github.com/godotengine/godot-builds/releases/download/4.5.1-stable/Godot_v4.5.1-stable_linux.x86_64.zip -o "$stage/godot.zip"
    cp "$stage/godot.zip" "$zip_path"
fi
# 4.5.1 の公式 SHA512-SUMS.txt。
digest='5bccbed65a94b82c7c319fdb15719ee8113a6e503976cc54e16f1c61fe95f3d74e5e40b8449b5bb89ff7f424574c20af01a4f5ef08b389e4dc338b245185b0b9'
echo "$digest  $zip_path" | sha512sum --check --status
unzip -p "$zip_path" Godot_v4.5.1-stable_linux.x86_64 >"$pkg/bin/godot"
chmod 755 "$pkg/bin/godot"
cp target/release/echo-well "$pkg/bin/"
cp LICENSE play.sh "$pkg/"
cp docs/PLAY.md "$pkg/README.md"
cp scenarios/*.json "$pkg/scenarios/"
(cd frontend && tar --exclude='.godot' -cf - .) | tar -xf - -C "$pkg/frontend"
python3 scripts/notices.py "$pkg/licenses/rust"
for notice in LICENSE.txt COPYRIGHT.txt; do
    curl -fsSL --retry 2 "https://raw.githubusercontent.com/godotengine/godot/4.5.1-stable/$notice" -o "$pkg/licenses/Godot-$notice"
done
tar -C "$stage" -czf "$stage/$name.tar.gz" "$name"
mv -f "$stage/$name.tar.gz" "dist/$name.tar.gz"
(cd dist && sha256sum "$name.tar.gz" >"$name.tar.gz.sha256")
echo "dist/$name.tar.gz"
