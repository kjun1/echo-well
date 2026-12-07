#!/usr/bin/env bash
# Export a standalone Godot player and pair it with its headless battle runtime.
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
[[ "$(uname -sm)" == 'Linux x86_64' ]] || { echo 'Linux x86_64 required' >&2; exit 1; }
tools/setup-host.sh export
# Keep useful panic locations without embedding the builder's local directories.
# The last matching remap wins, so list the more specific paths last.
project="$(pwd -P)"
cargo_home="$(cd -- "${CARGO_HOME:-$HOME/.cargo}" && pwd -P)"
remaps=(
    "--remap-path-prefix=$HOME=/build/home"
    "--remap-path-prefix=$cargo_home=/build/cargo"
    "--remap-path-prefix=$project=/build/pleatwake"
    "--remap-path-prefix=$project/target=/build/target"
)
printf -v CARGO_ENCODED_RUSTFLAGS '%s\x1f' "${remaps[@]}"
export CARGO_ENCODED_RUSTFLAGS="${CARGO_ENCODED_RUSTFLAGS%$'\x1f'}"
# A simultaneous editor launch builds without path remapping. It must not replace
# the candidate runtime between the Cargo build and the Godot export.
package_target="$project/target/package"
cargo build --release --locked --target-dir "$package_target"
mkdir -p dist
stage="$(mktemp -d)"
trap 'rm -rf -- "$stage"' EXIT
version=$(cargo metadata --locked --format-version 1 --no-deps |
    python3 -c 'import json, sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "pleatwake"))')
name="pleatwake-$version-linux-x86_64"
pkg="$stage/$name"
mkdir -p "$pkg/bin" "$pkg/licenses" "$pkg/tools"
tools/godot --headless --path frontend --import
tools/godot --headless --path frontend --export-release Linux "$pkg/bin/pleatwake-player"
test -x "$pkg/bin/pleatwake-player"
test -s "$pkg/bin/pleatwake-player.pck"
cp "$package_target/release/pleatwake" "$pkg/bin/"
cp LICENSE play.sh "$pkg/"
cp tools/session.sh "$pkg/tools/"
cp docs/PLAY.md "$pkg/README.md"
# The player contains the rendered song, not its raw sampler banks.
music="$pkg/licenses/music"
mkdir -p "$music"
cp authoring/music/samples/CREDITS.txt "$music/"
cp authoring/music/samples/keys/licenses/{CC-BY-3.0,CC0-1.0}.txt "$music/"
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
if LC_ALL=C grep -aF -e "$HOME/" -e "$cargo_home/" -e "$project/" "$pkg/bin/pleatwake" >/dev/null; then
    echo 'The game executable still contains a local build path.' >&2
    exit 1
fi
tar --numeric-owner --owner=0 --group=0 -C "$stage" -czf "$stage/$name.tar.gz" "$name"
mv -f "$stage/$name.tar.gz" "dist/$name.tar.gz"
(cd dist && sha256sum "$name.tar.gz" >"$name.tar.gz.sha256")
echo "dist/$name.tar.gz"
