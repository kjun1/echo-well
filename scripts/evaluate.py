#!/usr/bin/env python3
"""共通シードで難易度と方策を比較し、比較表の元データをJSONで出力する。"""

import argparse
import json
import subprocess
from pathlib import Path


def evaluate(binary: Path, start: int, colors: int) -> dict:
    """同じ96シードで全方策を走らせ、方策間の勝敗をシードごとに数える。

    Args:
        binary: ビルド済みCLIのパス。
        start: 連続96シードの先頭。
        colors: 出現する記号の種類数。

    Returns:
        方策別の分布、着地と連鎖の集計、同一シードの勝敗。
    """
    policies = {}
    for policy in ("random", "heuristic", "search"):
        command = [str(binary), "batch", policy, str(start), "96", "160", str(colors)]
        policies[policy] = json.loads(subprocess.check_output(command, text=True))
    comparisons = {}
    for first, second in (("heuristic", "random"), ("search", "heuristic"), ("search", "random")):
        counts = {"win": 0, "tie": 0, "loss": 0}
        for a, b in zip(policies[first]["runs"], policies[second]["runs"], strict=True):
            assert a["seed"] == b["seed"]
            delta = a["points"] - b["points"]
            counts["win" if delta > 0 else "loss" if delta < 0 else "tie"] += 1
        comparisons[f"{first}_vs_{second}_score"] = counts
    return {
        "colors": colors,
        "policies": {policy: run["summary"] for policy, run in policies.items()},
        "paired": comparisons,
    }


def main() -> None:
    """開発用・留保用のシード群を別々に集計して標準出力に書く。"""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=Path("target/release/echo-well"))
    parser.add_argument("--split", choices=["development", "holdout", "all"], default="all")
    parser.add_argument("--colors", type=int, nargs="+", choices=[2, 3, 4], default=[2, 3, 4])
    args = parser.parse_args()
    report = {"games_per_cell": 96, "piece_cap": 160, "splits": {}}
    for label, start in (("development", 0), ("holdout", 10000)):
        if args.split in ("all", label):
            report["splits"][label] = {
                "start_seed": start,
                "experiments": [evaluate(args.binary.resolve(), start, c) for c in args.colors],
            }
    print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
