# Working in the Pleatwake studio

The normal build reads committed game assets; it never installs LibreSprite, LMMS or FFmpeg. Authors edit the sources below, export them, inspect the result at play size, and commit source and output together. Release packages contain the Rust server and an exported Godot player and PCK, not the studio.

## Set up the tools you need

For headless development on Linux, install [rustup](https://rustup.rs/) and [mise](https://mise.jdx.dev/getting-started.html). Read the checked-in mise configuration, then run:

```sh
mise trust mise.toml
mise install
mise exec -- just setup
mise exec -- just doctor
```

The repository pins the Rust toolchain with rustfmt/Clippy in rust-toolchain.toml. mise installs the project's just version. With mise activated in your shell, use `just …` directly. `just` lists the recipes.

| Work | Supported tools used here | Interface and licensing |
|---|---|---|
| Simulation, content | Rust/Cargo 1.100.0, Bevy ECS 0.16.1, TOML, JSON Schema 2020-12 | rustup, cargo, serde and schemars. [Rust](https://github.com/rust-lang/rust) and [Bevy](https://github.com/bevyengine/bevy) use MIT/Apache-2.0 licensing; notices for linked components ship with the game. |
| Command line | mise 2026.12.3, just 1.59.0 | [mise](https://github.com/jdx/mise) and [just](https://github.com/casey/just) are MIT-licensed. No task runner is needed by players. |
| Draw and animate | [LibreSprite 1.3](https://github.com/LibreSprite/LibreSprite/releases/tag/v1.3) | GPL-2.0; edit the native timeline; batch-export PNG and JSON with tag/layer lists. |
| Compose and mix | [LMMS 1.2.2](https://github.com/LMMS/lmms/releases/tag/v1.2.2) | GPL-2.0-or-later; edit the Song Editor, instruments and FX Mixer, then use the stock `render` CLI. The selected third-party one-shots and SoundFont are included beside the editable project with [credits](../authoring/music/samples/CREDITS.txt); no pack download or external instrument plugin is needed to reopen it. |
| Media conversion | [FFmpeg](https://ffmpeg.org/legal.html), tested with 9.1 | Uses libvorbis/PCM for game assets; libx264/AAC for optional preview movies. FFmpeg's LGPL/GPL licensing depends on the build and enabled libraries; it is not redistributed. |
| Scenes and shipping | [Godot 4.5.1](https://github.com/godotengine/godot-builds/releases/tag/4.5.1-stable) | MIT with third-party notices. Use the editor for import and the Linux export preset with the matching release template for distribution. |
| Headless workspace | Docker and the [Dev Container CLI](https://github.com/devcontainers/cli), tested with CLI 0.91.0 | The CLI is MIT; the container uses the official Rust Debian image. Neither is included in a release. |

Linux x86_64 users can run `just setup-player` for the editor, `just setup-authoring` for both native creative apps, and `just setup-export` for the matching Linux template. The scripts fetch pinned upstream archives, check their hashes, and install outside the checkout. AppImages are extracted so FUSE is not needed. For a pinned FFmpeg, run `mise trust mise.authoring.toml`, `mise -E authoring install`, then `mise -E authoring exec -- just music-export` (or `just capture` in that environment). Alternatively install your distribution's **FFmpeg**. Install Xvfb and xauth for offline LMMS rendering on a machine without DISPLAY (on Debian: `ffmpeg xvfb xauth`). Graphical previews need a desktop or Xvfb with Mesa/OpenGL. Use the upstream installers for other host platforms. Set GODOT, LIBRESPRITE or LMMS to select the matching executable explicitly. Packaging is currently Linux x86_64 only.

### Dev Container

From the repository root: `devcontainer up --workspace-folder .` then `devcontainer exec --workspace-folder . just check`; alternatively use **Reopen in Container**. The non-root `maker` user runs the same tasks as a developer on the host. Use a normal checkout for this workspace mount; if you mount a linked worktree yourself, also mount its Git common directory at its recorded path. We run Codex on the host and use `devcontainer exec` for the headless shell. The shared project configuration does not bind a developer's home, credentials or GUI into other people's containers. If you run your own Codex CLI inside instead, provide that user's Codex home and skill mounts in your local configuration, with matching ownership and resolvable symlink targets.

## Edit → export → preview

| Editable source (authoritative) | Task | Runtime input |
|---|---|---|
| [Layered character projects](../authoring/art/) | `just edit-art neri`; `just art-export` | [PNG and tag metadata](../frontend/assets/art/) → [Godot SpriteFrames](../frontend/actors/frames/). The adapter preserves frame rectangles, durations and tag order; don't repaint exported sheets. |
| [Battle score](../authoring/music/) and [battle cues](../authoring/sfx/README.md) | `just edit-music` or `just edit-sfx`; `just sfx-export edge_bank edge_spend` renders only the named cues | Keep the [battle loop](../frontend/assets/audio/battle.ogg) and other one-shots untouched during cue edits. Use `just music-export` when deliberately rebuilding **both** sessions. |
| [TOML content and English text](../content/README.md) | `just check`; preview the affected front | Rust types and generated JSON Schemas validate shape. Semantic checks catch broken IDs, missing translations and impossible edits. The shipping runtime embeds its catalog. |
| [Godot project](../frontend/) | `just editor` | Edit the real battle scene, HUD, theme, audio buses, actors and animations; keep HP, intents, eligible rewards and rule resolution in Rust. |

Assign the composer’s imported AudioStream to a slot in the [score playlist](../frontend/audio/playlist.tres). Set looping in the stream import and update [sample credits](../authoring/music/samples/CREDITS.txt) for the recordings actually used. Preview at play level under an incoming warning and a build strike, then mute the sound: neither BGM playback nor a cue ending changes the simulation.

`just asset-export` runs both creative exports. `just play` and previews import the runtime resources before opening the player. GDScript and Rust are not drawing/DAW source formats. For an additional tool such as Krita, Inkscape or Ardour, introduce a real source and its export path when there is a concrete production need.

```sh
just preview character neri
just preview animation neri technique
just preview encounter reef cutting
just preview ui reward
just preview music battle
just capture animation neri attack
```

The encounter and reward previews start an isolated real Rust session on a free port and load editable TOML; other previews run without playing a battle. The [preview scene](../frontend/dev/preview.tscn) can also be run with F6 in Godot. For an automated capture on Linux, prefix `just capture …` with `xvfb-run -a`. Godot's built-in movie mode renders the sequence; FFmpeg writes an MP4 and a PNG to `target/previews/`. These views and tools are excluded from the product preset.

## Build and release

Use `just build` for the headless runtime, `just check` for rules/content, and `just scene-check` for real input over WebSocket. Use `just package` for the Linux distribution. Verify the resulting archive in dist/, launch its **ordinary** play.sh, and check a placement, actor motion, audio mute and clean shutdown. For the release-window check, install xdotool and ImageMagick on the test host, then run `xvfb-run -a -s '-screen 0 1440x900x24' tools/smoke-export.sh /absolute/path/to/unpacked-folder`. This sends ordinary window inputs without loading a development script into the released game. CI uses these same tasks. After main passes, push a new version tag matching the crate version. The release job publishes the verified archive and checksum; it does not rebuild a different game or replace existing assets. See [the production decision](https://github.com/kjun1/pleatwake/discussions/39).

## Editing the expedition player

The application shell switches among the Godot scenes in [journey/](../frontend/journey/). The chart reads the runtime's nodes, exits and availability; edit the authored route and service transactions in [content/](../content/README.md), not in the chart's drawing or input code. Check a new crew in the picker and in a real battle. Actor keys select [SpriteFrames rigs](../frontend/actors/rigs.tres); the stage sky gradient comes from the [sky scene](../frontend/arena/sky.tscn), independently of the opponent's tint. Screens share the [game theme](../frontend/ui/game_theme.tres).

Shop, event and rest have individual inherited scenes based on the shared service view. Replace a scene in the [waypoint router](../frontend/journey/visit.tscn) to change just that experience. Set the font in the shared theme.

Battle, boss and camp initially share the provisional stream without restarting it. Different assignments crossfade; empty slots fade to silence. Preview a slot with `just preview music boss`. Gain on the master, music and effects buses stays independent of the score transition and warning duck.

Use `xvfb-run -a just scene-check` on a headless host. It uses a disposable profile because it exercises Continue and invalid saves. The Linux package smoke launches the player twice: it enters a fight through title, crew and chart; saves, quits, continues in a fresh process and verifies another lock reached the checkpoint.
