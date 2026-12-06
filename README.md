# Echo Well

Echo Well is being developed as a **falling-puzzle deckbuilding roguelite with character-driven RPG battles**. You place a piece to shape the board and decide how your character responds to an enemy. Between fights, rewards can change what will fall in the next well. The **deck is the supply of pieces or piece components**: adding, removing or changing entries alters future draws. Character abilities, relics and passives are a separate part of the build: they can change what constitutes a match or what a match does in battle. You play the puzzle, not a hand of cards.

The intended battle screen puts the well and preview on the left and the player and enemy in the larger space on the right. Expressive, hand-drawn pixel animation carries the action against a quieter Y2K editorial backdrop. The jazzy UK garage and 2-step soundtrack sets the mood; it does not set the puzzle clock. See the [gameplay direction](https://github.com/kjun1/echo-well/discussions/28) and [art, motion and sound direction](https://github.com/kjun1/echo-well/discussions/29).

## Playable mechanics prototype (alpha.3)

**Expedition (press E at the start screen)** is a playable three-stage experiment. Reach each score target before your pair budget runs out. After the first two stages, choose a reward: **Twin Spool** changes the supply, **Seams** opens diagonal echoes, and **Triads** also clears straight lines of identical shapes. Your board and score reset in the next well, but your rewards stay with you. A double that was awkward in the first well can become the start of a three-of-a-kind in the next. Read the [experiment and balance findings](https://github.com/kjun1/echo-well/discussions/24) for what the comparison actually showed.

![Choose a supply or rule reward between Expedition stages](docs/expedition.png)

**Classic (press Enter)** remains the standalone score attack: matching ends with a different middle clear horizontally or vertically. **○ △ ○ clears; ○ ○ ○ stays.** No Expedition rules are active here. The `echo-well/1` baseline, its archived journals and the [previous alpha](https://github.com/kjun1/echo-well/releases/tag/v1.0.0-alpha.2) remain available.

**What the alpha does not show yet:** Twin Spool changes the generated stream; it is not an editable piece collection. Stage score targets are not RPG battles, and the current Godot screen is a mechanics test client, not the visual target. The role of Echo in the finished game is still open.

## Play on Linux

**[Download the Linux x86_64 build from Releases](https://github.com/kjun1/echo-well/releases).** Download the archive and its matching `.sha256` file. Verify the checksum before extracting the archive, then run `./play.sh` from the extracted directory. Godot and the headless CLI are included.

Press **Enter** for Classic or **E** for Expedition. Use **← →** to move, **↑** to swap the stones, **↓** to drop one row, **Space** to drop and lock immediately, and **P** to pause. See the [player guide and system requirements](docs/PLAY.md) for all controls.

## Run from source

The tested Linux toolchain is Rust/Cargo 1.100.0 and Godot 4.5.1. The headless game does not require Godot.

```sh
cargo build --release --locked
target/release/echo-well scenario scenarios/cascade.json
target/release/echo-well batch search 10000 32 160 3
target/release/echo-well experiment > expedition-results.json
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

- Start with the [puzzle-combat loop](https://github.com/kjun1/echo-well/discussions/28) and [next playable milestone](https://github.com/kjun1/echo-well/milestone/4). Use [Discussions](https://github.com/kjun1/echo-well/discussions) to propose an idea.
- Design research: [six games compared across twelve mechanics](https://github.com/kjun1/echo-well/discussions/14) · [conceptual model and current implementation](https://github.com/kjun1/echo-well/discussions/15) · [migration and evaluation](https://github.com/kjun1/echo-well/discussions/16).
- Alpha records: [why echoes were chosen](https://github.com/kjun1/echo-well/discussions/3) · [architecture](https://github.com/kjun1/echo-well/discussions/4) · [balance results from 1,728 games](https://github.com/kjun1/echo-well/discussions/5) · [implementation and validation inventory](https://github.com/kjun1/echo-well/discussions/6).
- Use [Issues](https://github.com/kjun1/echo-well/issues) for reproducible bugs and work with clear acceptance criteria. See the [Echo Well project board](https://github.com/users/kjun1/projects/2) for priorities and status.
- The [development guide](AGENTS.md) covers verification, pull requests, and tagged releases.

The game code is [MIT licensed](LICENSE). The Linux package includes the notices for the software it bundles.
