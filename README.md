# Pleatwake

**Pleatwake is a single-player falling-puzzle RPG about guiding a migrating flock of sailcloth.** Choose Neri, whose Fold corners can store a parry, or Lio, whose smaller cutter's pack rewards an opening-wave Cut. Both lead the same flock; they start with different health, guard limits, pairs and abilities.

Chart your course from Selvedge Shoal to the Long Mantle. After a fight, take a reward that edits the falling supply or changes how a clear works. At a fork, weigh another fight and its purse against a repair or a signal-kite salvage. Spend what you carry at the market before the boss. You can inspect the build, suspend a crossing, and continue from the title. A new crossing starts with a fresh kit.

![Lio chooses between the Mending Loft and Crossgrain Reach after clearing Selvedge Shoal](docs/pleatwake.png)

## Play

[Download Pleatwake for Linux x86_64](https://github.com/kjun1/pleatwake/releases/tag/v0.3.0-alpha.1), verify the archive against its SHA-256 file, unpack it and run `./play.sh`. The native Linux player and battle runtime are included; no editor, Rust or creative tools are needed. Choose **New journey** at the title. On the loom, **← →** move, **↑** flips a pair, **Space** locks it and **P** pauses. See the [player guide](docs/PLAY.md) for the route, saves and controls. The provisional backing track and its [sample credits](authoring/music/samples/CREDITS.txt) are unchanged.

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

[Current product direction and roadmap](https://github.com/kjun1/pleatwake/discussions/48) · [M3: Complete Run](https://github.com/kjun1/pleatwake/milestone/8) · [Identity and design decisions](https://github.com/kjun1/pleatwake/discussions/36) · [Issues](https://github.com/kjun1/pleatwake/issues) · [Project board](https://github.com/users/kjun1/projects/2) · [Development and releases](AGENTS.md)

All rights reserved for new original project material. See the [copyright notice](LICENSE) for the scope, previously MIT-licensed material, and third-party licenses.
