# Headless play

Run `pleatwake stdio` for one JSON request per line, or `pleatwake serve 8765` for local WebSockets (port 0 picks a free port). The window uses the same battle as the CLI. Each connection owns one run.

```jsonl
{"op":"new","seed":42,"loadout":"lio","run":"migration"}
{"op":"choose_node","node":"shoal"}
{"op":"snapshot"}
{"op":"step","action":"left"}
{"op":"step","action":"hard_drop"}
```

The seed is optional. An observation on the `pleatwake/3` wire returns `ok`, `version`, `seed`, `snapshot`, `legal` and `events`. Board rows are in screen order, top row first; 0 is empty. Each nonzero code resolves through `snapshot.tiles` to its stable ID, name, verb, icon and color. A pair's first tile is at its origin. In a `column` the second tile is below; in a `row` it is to the right. A horizontal pair separates downward on lock before the first wave. Send an action from `legal`. Movement, flipping, soft drop and hard drop take effect immediately; they do not consume wall time or advance the gravity countdown. Each explicit `wait` advances the simulation by one tick and reduces that countdown by one. At zero the pair falls one cell, or locks if it cannot descend. Locking starts the next pair with a fresh countdown. The window sends waits on its clock while unpaused; observations do not advance it. Locked pairs advance the enemy's intent. Animation and music never advance simulation time.

## Traverse and suspend a run

`new` selects a `loadout` (or the authored default) and an optional expedition ID in `run` (otherwise the seed picks from `runs`), then starts on the selected map. Read `loadouts` for the crew, initial deck and abilities. In the map phase, `map_nodes` contains IDs, links in `next`, labels, node kind, and visited/available/reachable flags. An unvisited node that is no longer reachable was bypassed at an earlier fork. Send `{"op":"choose_node","node":"ID_FROM_MAP"}` only for an available destination. A battle spawns its first pair. A service instead exposes `visit_choices`, with costs, actual healing, currency and an optional inventory edit. Send `{"op":"choose_visit","node":"CURRENT_ID","choice":"ENABLED_ID"}`. Rest and event decisions apply once and leave. In a shop, each purchase leaves the shop open and marks its item `purchased`. An `exit` choice returns to the map. Camp rewards also return to the map. The wallet is `coins`; `visit_log` records the choice ID and name, actual HP/coin deltas and any applied deck edit. A boss win or any loss is terminal.

`{"op":"save"}` returns `ok`, `version` and an opaque string `checkpoint` rather than a snapshot. Store that string intact. To resume, send `{"op":"load","checkpoint":"…"}` to a fresh or existing session. Successful restoration returns an observation without replaying visual effects. Invalid input, an incompatible content version or a preview/normal mismatch leaves the existing session unchanged. This version reconstructs the run from its seed, expedition, crew and accepted inputs. The safety limits are 2 MiB, 200,000 accepted commands and 16,384 runs of consecutive identical commands. If a session exceeds the limit the runtime reports an error rather than saving a partial game.

## Reading the campaign

- `run_id/run_name` and `deck_id/deck_name` identify the campaign and its **opening** pattern deck. `deck` is the live inventory after any camp edits. Each entry has a stable numeric ID, pattern ID, shape, tiles and its own first-wave strike power; a pair's own draw ID is distinct from its inventory `entry_id`. `next` is already committed.
- `battle` counts encounters actually entered (0 before the first one). The fixed `front_count` is the combat-stage reference route length, not a prediction of the number of battles on a chosen path. `stage_id/stage_name`, `enemy_id/enemy` and `hero_id/hero_name` describe the current front. Actor keys and tints select presentation assets, not combat logic.
- `intent` includes its stable `id`, display `name`, incoming `damage`, `in_pairs` countdown and `cut_interrupt` flag. `abilities` provides the owned techniques (starting and learned), names and descriptions; `cues` maps semantic cues to sound keys. `effect` events report applied quantities, source, target, kind and causal wave. A capped heal or guard gain never reports the nominal amount as applied.
- `catch_ready` is a single fight-local charge. A cleared Fold group earns one if a tile touches same-kind neighbors **both horizontally and vertically** in that wave. A straight line still gives guard but does not prime Thread Catch. On a later lock, a Cut clear can spend the charge to cancel an enemy attack due on that lock. A freely interruptible attack is interrupted normally and the charge is kept. Killing the enemy prevents retaliation and also does not spend the charge.
- Event order at lock: resolve every clear (including any spend of a previously held relic charge after tile effects, first-wave piece power, and techniques); if the foe survives, resolve its due intent or cancel it. A paid cancellation emits `effect{source:"thread_catch",target:"enemy",kind:"parry",wave,amount}` with the first Cut wave and the full prevented blow. Finally, if both fighters survive and a Fold corner occurred, fill an empty charge and emit `effect{source:"thread_catch",target:"hero",kind:"prime",wave,amount:1}` with the first corner wave. Thus a charge spent this lock can be refreshed, but a charge first earned this lock cannot pay for it. An occupied charge does not stack or emit another prime. A new front starts uncharged; a lock with no clear deals no incidental damage.
- `relics` lists equipment in acquisition order, separate from `abilities` and the pieces in `deck`. Each relic identifies its display name, description, bank and optional required base. `charged_relics` lists IDs of bases with encounter-local charge. The `charge` effect has the base relic as source, hero as target and amount 1. A spend reports enemy `damage` with the base relic as source, the causal wave and actual damage. A vertical Cut triple charges Seam Ripper; a Bloom clear charges Dew Spindle even when no healing was applied. A charge is banked only after both combatants survive the lock. Neither spending nor a later cascade can recharge a relic on that same lock. The next encounter keeps the equipment and clears its charge.
- At a camp, use `snapshot.offers`. Each offer has an ID, display name, description, icon key and the actual `deck_after` it would produce. Its `grant` is null for a deck-only edit, or the relic/upgrade it grants. A pure upgrade can have exactly the same deck before and after. Only currently eligible offers are present; use their IDs rather than relying on the index or count. Send `{"op":"choose_reward","battle":1,"reward":"ID_FROM_OFFER"}` with the current battle number. A rejected or repeated choice returns `{"ok":false,"error":"..."}` and leaves the campaign unchanged. After accepting an edit, use the returned state rather than locally editing the deck or advancing the stage.

Start another campaign with `new`; close stdin or the socket to exit. The version identifies the wire contract; a seed reproduces draws for the **same authored content and inputs**, not for arbitrary edited catalogs.

## Previewing work in progress

For a socket that starts at a particular front instead of the opening:

```sh
PLEATWAKE_CONTENT_DIR=content cargo run --locked -- preview reef cutting 8765
# Start directly at the camp, ready to choose one of its real deck edits:
PLEATWAKE_CONTENT_DIR=content cargo run --locked -- preview reef_mite cutting 8765 --reward
```

Run one server at a time on a given port. Preview uses the ordinary protocol: each connection and each `new` starts from the selected stage and deck. `--reward` seeds the real camp state for development; it cannot select a route's finale. An exact stage ID takes precedence over an enemy ID. An enemy ID works only when exactly one stage uses it. An authored stage not on the normal route can also be previewed: if it has a camp, the preview leads into the ordinary finale; otherwise the preview ends there. This does not add a game mode to the title screen.

Without the environment override, the binary uses the content embedded at build time. The override reads all TOML fragments in the rules, encounters, en and presentation directories at startup. Restart after editing them. [Content authoring](../content/README.md) describes how to validate changes before opening the preview.
