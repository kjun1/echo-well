# Echo Well

Echo Well is being developed as a falling-block deckbuilding roguelike. You choose where to place a piece, but you also choose **which placements will pay off in the next encounter**. Over a run, you collect rules and abilities that change how the board works. Two builds facing the same board and the same next piece should give you different reasons to keep a stone or clear it. Here, a “deck” means a combination of rules; cards and hands are still open design questions. See the [project direction and open choices (Discussion #13)](https://github.com/kjun1/echo-well/discussions/13).

## What you can play now

The playable alpha is a single-board score attack. Guide falling pairs of stones to make an *echo*: two identical shapes with a different shape between them, vertically or horizontally. **○ △ ○ clears; ○ ○ ○ stays.** Take an immediate clear, or leave the middle stone in place to set up a chain with the next pair.

The alpha does not yet include runs or reward choices. Its echo ruleset, `echo-well/1`, is the baseline for comparing new builds. The [first published alpha](https://github.com/kjun1/echo-well/releases/tag/v1.0.0-alpha.1) uses the same rules and has a Japanese interface.

![Echo Well after 14 pairs, with a score of 150 and a 30-point echo](docs/gameplay.png)

## Play on Linux

**[Download the Linux x86_64 build from Releases](https://github.com/kjun1/echo-well/releases).** Download the archive and its matching `.sha256` file. Verify the checksum before extracting the archive, then run `./play.sh` from the extracted directory. Godot and the headless CLI are included.

Press **Enter** to start. Use **← →** to move, **↑** to swap the stones, **↓** to drop one row, **Space** to drop and lock immediately, and **P** to pause. See the [player guide and system requirements](docs/PLAY.md) for all controls.

## Run from source

The tested Linux toolchain is Rust/Cargo 1.100.0 and Godot 4.5.1. The headless game does not require Godot.

```sh
cargo build --release --locked
target/release/echo-well scenario scenarios/cascade.json
target/release/echo-well batch search 10000 32 160 3
./play.sh
```

The Rust/Bevy ECS runtime plays a complete game without a display. Godot sends commands over a local WebSocket and renders the observations it receives. The CLI uses the same actions to inspect the board and reconstruct a position from a seed and action history. See the [CLI and protocol reference](docs/protocol.md) for examples. If Godot is not on your PATH, use `GODOT=/absolute/path/to/godot ./play.sh`.

## Verify a change

```sh
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
./play.sh --headless --script res://ui_smoke.gd
```

After a release build, run `python3 scripts/evaluate.py` (Python 3.10 or newer) to reproduce the [balance baseline](tests/data/evaluation.json). It compares random placement, a one-piece heuristic, and a search that looks one pair ahead, each with two, three, and four stone types.

## Contribute

- Start with the [project direction](https://github.com/kjun1/echo-well/discussions/13) for the goals and open questions. Use [Discussions](https://github.com/kjun1/echo-well/discussions) to propose an idea.
- Design research: [six games compared across twelve mechanics](https://github.com/kjun1/echo-well/discussions/14) · [conceptual model and current implementation](https://github.com/kjun1/echo-well/discussions/15) · [migration and evaluation](https://github.com/kjun1/echo-well/discussions/16).
- Alpha records: [why echoes were chosen](https://github.com/kjun1/echo-well/discussions/3) · [architecture](https://github.com/kjun1/echo-well/discussions/4) · [balance results from 1,728 games](https://github.com/kjun1/echo-well/discussions/5) · [implementation and validation inventory](https://github.com/kjun1/echo-well/discussions/6).
- Use [Issues](https://github.com/kjun1/echo-well/issues) for reproducible bugs and work with clear acceptance criteria. See the [Echo Well project board](https://github.com/users/kjun1/projects/2) for priorities and status.
- The [development guide](AGENTS.md) covers verification, pull requests, and tagged releases.

The game code is [MIT licensed](LICENSE). The Linux package includes the notices for the software it bundles.
