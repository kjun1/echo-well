# Pleatwake

Neri runs along the leading seam of a migrating flock of sailcloth. Ahead, a Kite Mite catches the first sail. Behind it, a Hem Heron waits on the crosswind. Guide the flock through all four fronts before the Long Mantle closes around it.

**Pleatwake is a single-player falling-puzzle RPG.** Place pairs on the loom; clear Cut to strike, Fold to guard, or Bloom to heal. The enemy’s forecast tells you which landing will draw a counterattack. Between fights you tailor the bag of pairs that will actually fall and choose how Neri can use them.

At the first camp, **Seam Ripper** adds a Cut/Cut pair and lets a vertical seam store a second strike. **Dew Spindle** adds Bloom/Bloom: a heal can store a strike for your next Fold clear, even at full health. Or thin the bag with **Travel Light** and decide later. Further along the route you can edit the deck again or expand your relic’s rule. See the [player guide](docs/PLAY.md#choose-neris-build) for a placement example for each build.

![Neri releases stored Dew against the Long Mantle after learning Rainstitch](docs/pleatwake.png)

## Play

[Download Pleatwake for Linux x86_64](https://github.com/kjun1/pleatwake/releases/tag/v0.2.0-alpha.1), verify the archive against its SHA-256 file, unpack it and run `./play.sh`. The native Linux player and battle runtime are included; no editor, Rust or creative tools are needed. **Enter** starts the journey, **← →** move, **↑** flips a pair, **Space** locks it, and **P** pauses. See the [player guide](docs/PLAY.md) for combat, deck edits and system requirements.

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

[Current product direction and roadmap](https://github.com/kjun1/pleatwake/discussions/48) · [M2: Build Diversity](https://github.com/kjun1/pleatwake/milestone/7) · [Identity and design decisions](https://github.com/kjun1/pleatwake/discussions/36) · [Issues](https://github.com/kjun1/pleatwake/issues) · [Project board](https://github.com/users/kjun1/projects/2) · [Development and releases](AGENTS.md)

All rights reserved for new original project material. See the [copyright notice](LICENSE) for the scope, previously MIT-licensed material, and third-party licenses.
