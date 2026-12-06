"""Cargo が解決した各クレートの配布用ライセンスを集めます。"""

import json
import shutil
import subprocess
import sys
from pathlib import Path


def collect(destination: Path) -> None:
    """Linux 向け依存関係のライセンス原文と対応表を出力します。

    Args:
        destination: 配布物内でライセンスをまとめるディレクトリ。

    Raises:
        RuntimeError: クレートにライセンス文書が見つからない場合。
        subprocess.CalledProcessError: Cargo が依存関係を解決できない場合。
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
            raise RuntimeError(f"{name}: ライセンス原文がありません")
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
