# Headless play

Run `pleatwake stdio` for one JSON request per line, or `pleatwake serve 8765` for local WebSockets (port 0 picks a free port). The window uses the same battle as the CLI. Each connection owns one run.

```jsonl
{"op":"new","seed":42}
{"op":"snapshot"}
{"op":"step","action":"left"}
{"op":"step","action":"hard_drop"}
```

The seed is optional. Success returns `ok`, `version`, `seed`, `snapshot`, `legal` and `events`. Board rows are in screen order, top row first; 0 is empty. Each nonzero code resolves through `snapshot.tiles` to its stable ID, name, verb, icon and color. A pair's first tile is on top. Send an action from `legal`; the window sends `wait` while unpaused if there is no input. Accepted actions advance one tick; observations do not. Locked pairs advance the enemy's intent. Animation and music never advance simulation time.

## Reading the campaign

- `run_id/run_name` and `deck_id/deck_name` identify the campaign and its **opening** pattern deck. `deck` is the live inventory after any camp edits. Each entry has a stable numeric ID; a pair's own draw ID is distinct from its inventory `entry_id`. `next` is already committed.
- `battle` counts from 1; `front_count` is the length of the active route. `stage_id/stage_name`, `enemy_id/enemy` and `hero_id/hero_name` describe the current front. Actor keys and tints select presentation assets, not combat logic.
- `intent` includes its stable `id`, display `name`, incoming `damage`, `in_pairs` countdown and `cut_interrupt` flag. `abilities` provides the current hero's IDs, names and descriptions; `cues` maps semantic cues to sound keys. `effect` events report applied quantities, source, target, kind and causal wave. A capped heal or guard gain never reports the nominal amount as applied.
- At a camp, use `snapshot.offers`. Each offer has an ID, display name, description, icon key and the actual `deck_after` it would produce. Send `{"op":"choose_reward","battle":1,"reward":"ID_FROM_OFFER"}` with the current battle number. A rejected or repeated choice returns `{"ok":false,"error":"..."}` and leaves the campaign unchanged. After accepting an edit, use the returned state rather than locally editing the deck or advancing the stage.

Start another campaign with `new`; close stdin or the socket to exit. The version identifies the wire contract; a seed reproduces draws for the **same authored content and inputs**, not for arbitrary edited catalogs.

## Previewing work in progress

For a socket that starts at a particular front instead of the opening:

```sh
PLEATWAKE_CONTENT_DIR=content cargo run --locked -- preview reef cutting 8765
# Start directly at the camp, ready to choose one of its real deck edits:
PLEATWAKE_CONTENT_DIR=content cargo run --locked -- preview reef_mite cutting 8765 --reward
```

Run one server at a time on a given port. Preview uses the ordinary protocol: each connection and each `new` starts from the selected stage and deck. `--reward` seeds the real camp state for development; it cannot select a route's finale. An exact stage ID takes precedence over an enemy ID. An enemy ID works only when exactly one stage uses it. An authored stage not on the normal route can also be previewed: if it has a camp, the preview leads into the ordinary finale; otherwise the preview ends there. This does not add a game mode to the title screen.

Without the environment override, the binary uses the content embedded at build time. The override reads all four TOML files at startup. Restart after editing them. [Content authoring](../content/README.md) describes how to validate changes before opening the preview.
