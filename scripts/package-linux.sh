#!/usr/bin/env bash
# Bundle the official Godot binary so players need neither Rust nor a separate Godot install.
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
[[ "$(uname -sm)" == 'Linux x86_64' ]] || { echo 'Linux x86_64 required' >&2; exit 1; }
# Keep useful panic locations without embedding the builder's local directories.
# The last matching remap wins, so list the more specific paths last.
project="$(pwd -P)"
cargo_home="$(cd -- "${CARGO_HOME:-$HOME/.cargo}" && pwd -P)"
remaps=(
    "--remap-path-prefix=$HOME=/build/home"
    "--remap-path-prefix=$cargo_home=/build/cargo"
    "--remap-path-prefix=$project=/build/echo-well"
    "--remap-path-prefix=$project/target=/build/target"
)
printf -v CARGO_ENCODED_RUSTFLAGS '%s\x1f' "${remaps[@]}"
export CARGO_ENCODED_RUSTFLAGS="${CARGO_ENCODED_RUSTFLAGS%$'\x1f'}"
cargo build --release --locked --target-dir target
cache="${XDG_CACHE_HOME:-$HOME/.cache}/echo-well-tools/4.5.1"
mkdir -p "$cache" dist
stage="$(mktemp -d)"
trap 'rm -rf -- "$stage"' EXIT
version=$(cargo metadata --locked --format-version 1 --no-deps |
    python3 -c 'import json, sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "echo-well"))')
name="echo-well-$version-linux-x86_64"
pkg="$stage/$name"
mkdir -p "$pkg/bin" "$pkg/licenses" "$pkg/frontend" "$pkg/scenarios"
zip_path="$cache/godot.zip"
if [[ ! -f "$zip_path" ]]; then
    curl -fL --retry 2 https://github.com/godotengine/godot-builds/releases/download/4.5.1-stable/Godot_v4.5.1-stable_linux.x86_64.zip -o "$stage/godot.zip"
    cp "$stage/godot.zip" "$zip_path"
fi
# Digest from the official 4.5.1 SHA512-SUMS.txt.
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
# The standard library is statically linked and needs notices beyond the Cargo.lock packages.
stdlib="$pkg/licenses/rust-stdlib"
mkdir -p "$stdlib"
rust_doc="$(rustc --print sysroot)/share/doc/rust"
cp "$rust_doc/COPYRIGHT-library.html" "$stdlib/"
cp -R "$rust_doc/licenses" "$stdlib/"
rust_rev=$(rustc -vV | awk '/^commit-hash:/ {print $2}')
for notice in LICENSE-MIT LICENSE-APACHE COPYRIGHT; do
    curl -fsSL --retry 2 "https://raw.githubusercontent.com/rust-lang/rust/$rust_rev/$notice" -o "$stdlib/$notice"
done
for notice in LICENSE.txt COPYRIGHT.txt; do
    curl -fsSL --retry 2 "https://raw.githubusercontent.com/godotengine/godot/4.5.1-stable/$notice" -o "$pkg/licenses/Godot-$notice"
done
if LC_ALL=C grep -aF -e "$HOME/" -e "$cargo_home/" -e "$project/" "$pkg/bin/echo-well" >/dev/null; then
    echo 'The game executable still contains a local build path.' >&2
    exit 1
fi
tar --numeric-owner --owner=0 --group=0 -C "$stage" -czf "$stage/$name.tar.gz" "$name"
mv -f "$stage/$name.tar.gz" "dist/$name.tar.gz"
(cd dist && sha256sum "$name.tar.gz" >"$name.tar.gz.sha256")
echo "dist/$name.tar.gz"
