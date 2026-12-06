# Pleatwake

Neri runs along the leading seam of a migrating flock of sailcloth. Ahead, a Kite Mite catches the first sail. Behind it, a Hem Heron waits on the crosswind. Guide the flock through all four fronts before the Long Mantle closes around it.

**Pleatwake is a single-player falling-puzzle RPG.** Place paired tiles on the left-hand loom; connect three Cut tiles to strike, Fold to guard, or Bloom to mend. On the right, watch the opponent's next move. Clearing Fold on the pair an enemy intends to strike lets Neri answer with **Bias Cut**. A Fold group that turns a corner also banks a **Thread Catch**. Save a Cut clear for a later attack lock and spend that Catch to parry. Empty drops no longer chip away at the opponent. Between fights you tailor the pairs that will actually fall. Reach Breakwater Reef and you can take a Dawn Patch, adding a healing Bloom/Bloom pair before the final front.

![Neri spends a banked Thread Catch to parry a four-damage Kite Mite strike](docs/pleatwake.png)

## Play

[Download Pleatwake for Linux x86_64](https://github.com/kjun1/pleatwake/releases/tag/v0.1.0-alpha.6), verify the archive against its SHA-256 file, unpack it and run `./play.sh`. The native Linux player and battle runtime are included; no editor, Rust or creative tools are needed. **Enter** starts the journey, **← →** move, **↑** flips a pair, **Space** locks it, and **P** pauses. See the [player guide](docs/PLAY.md) for combat, deck edits and system requirements.

Listen for a short doublet: the **next pair you lock** will trigger the forecast attack unless you defeat or interrupt the foe. On victory, the final hit gives way to the creature's exit and Neri's answering phrase before you tailor the next deck. In *Pressure Map*, the electric piano plays a syncopated rhythm against a repeating two-bar bass line. Listen for the organ’s three-note call, a whole bar of space, then its answer. Its two-step pulse never controls a placement. [Sample credits and licenses](authoring/music/samples/CREDITS.txt).

## Develop

Pleatwake uses Rust/Bevy ECS, Godot 4.5.1 and an authored TOML catalog. Start with rustup and mise installed:

```sh
mise trust mise.toml
mise install
mise exec -- just setup
mise exec -- just check
mise exec -- just setup-player
mise exec -- just play
```

Use the [production guide](docs/production.md) to edit layered LibreSprite artwork and LMMS projects, export assets, preview individual animations or encounters, use the headless Dev Container, and package the Linux player. [Content definitions](content/README.md) explain how to add encounters and deck edits with existing mechanics. The [protocol reference](docs/protocol.md) is for tools that play the headless game.

[Current product direction and roadmap](https://github.com/kjun1/pleatwake/discussions/48) · [M1: Core Gameplay](https://github.com/kjun1/pleatwake/milestone/6) · [Identity and design decisions](https://github.com/kjun1/pleatwake/discussions/36) · [Issues](https://github.com/kjun1/pleatwake/issues) · [Project board](https://github.com/users/kjun1/projects/2) · [Development and releases](AGENTS.md)

All rights reserved for new original project material. See the [copyright notice](LICENSE) for the scope, previously MIT-licensed material, and third-party licenses.
