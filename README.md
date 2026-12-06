# Pleatwake

Neri runs along the leading seam of a migrating flock of sailcloth. Ahead, a Kite Mite catches the first sail. Behind it, a Hem Heron waits on the crosswind. Guide the flock through all three fronts before the Long Mantle closes around it.

**Pleatwake is a single-player falling-puzzle RPG.** Place paired tiles on the left-hand loom; connect three Cut tiles to strike, Fold to guard, or Bloom to mend. On the right, watch the opponent's next move. Clearing Fold on the pair an enemy intends to strike lets Neri answer with **Bias Cut**. Between fights you tailor the actual supply of falling pairs: add a Razor Pleat, travel lighter, or rebind an entry with Cross Stitch.

![Neri guides a landing on the loom as a folded creature telegraphs its next attack](docs/pleatwake.png)

## Play

[Download Pleatwake for Linux x86_64](https://github.com/kjun1/pleatwake/releases/tag/v0.1.0-alpha.1), verify the archive against its SHA-256 file, unpack it and run `./play.sh`. The runtime and Godot are included. **Enter** starts the journey, **← →** move, **↑** flips a pair, **Space** locks it, and **P** pauses. See the [player guide](docs/PLAY.md) for combat, deck edits and system requirements.

## Develop

Use Rust/Cargo 1.100.0 and Godot 4.5.1. From a source checkout:

```sh
cargo test --locked
./play.sh
```

The launcher builds the Rust runtime, starts a local WebSocket server on a free port, launches Godot and stops the server on exit. If Godot is not on PATH, set `GODOT` to the executable. To play programmatically, run `cargo run --locked -- stdio`; the [request reference](docs/protocol.md) describes battle observations and controls.

[Identity and design decisions](https://github.com/kjun1/pleatwake/discussions/36) · [Issues](https://github.com/kjun1/pleatwake/issues) · [Project board](https://github.com/users/kjun1/projects/2) · [Development and releases](AGENTS.md)

Code and original artwork are distributed under [MIT](LICENSE). Bundled third-party components retain their own notices.
