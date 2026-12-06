"""Collect distribution notices for the crates resolved by Cargo."""

import json
import shutil
import subprocess
import sys
from pathlib import Path


def collect(destination: Path) -> None:
    """Copy license texts and write an index for Linux dependencies.

    Args:
        destination: Directory for the notices inside the release package.

    Raises:
        RuntimeError: A crate has no recognizable license file.
        subprocess.CalledProcessError: Cargo could not resolve the dependency metadata.
    """
    output = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked",
         "--filter-platform", "x86_64-unknown-linux-gnu"], text=True
    )
    index = []
    for package in json.loads(output)["packages"]:
        if not package["source"]:
            continue
        directory = Path(package["manifest_path"]).parent
        name = f"{package['name']}-{package['version']}"
        candidates = [p for p in directory.iterdir()
                      if p.name.upper().startswith(("LICEN", "COPYING", "NOTICE", "UNLICENSE"))]
        if not candidates:
            raise RuntimeError(f"{name}: no license text found")
        target = destination / name
        target.mkdir(parents=True, exist_ok=True)
        for path in candidates:
            if path.is_dir():
                shutil.copytree(path, target / path.name, dirs_exist_ok=True)
            else:
                shutil.copyfile(path, target / path.name)
        index.append(f"{name}\t{package['license']}\n")
    (destination / "INDEX.tsv").write_text("".join(index), encoding="utf-8")


if __name__ == "__main__":
    collect(Path(sys.argv[1]))
