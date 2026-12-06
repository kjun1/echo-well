# CLI and protocol reference

Build with `cargo build --release --locked`, then run the examples from the project root. In the Linux distribution, use `bin/echo-well` in place of `target/release/echo-well`.

```sh
target/release/echo-well stdio <<'JSONL'
{"op":"new","seed":8,"colors":3}
{"op":"legal"}
{"op":"step","action":"left"}
{"op":"step","action":"hard_drop"}
{"op":"text"}
{"op":"advance","to":24}
{"op":"save"}
{"op":"end"}
JSONL
```

Standard input and output use one JSON request and one JSON response per line. For WebSocket access, start `echo-well serve 8765` and connect to the local URL it prints. Send the same JSON request in a single text message. Pass port `0` to let the OS choose a free port. Each connection owns an independent game; disconnecting discards it.

| Operation | Arguments and behavior |
| --- | --- |
| `new` | Start a game on an empty board. Optional `seed`: unsigned 64-bit integer; generated if omitted. Optional `colors`: 2–4, default 3. Replaces the current game. |
| `snapshot` / `legal` | Return the current state and legal actions without advancing time. |
| `step` | Apply one `action`: `left`, `right`, `flip`, `soft_drop`, `hard_drop`, or `wait`. Return the result and events for that tick. |
| `advance` | Wait until the **absolute** tick `to`. Advance by at most 10,000 ticks per request. Stop early at game over and return every intervening event in order. |
| `events` | Read the most recent update's events without consuming them. Empty immediately after starting or restoring a game. |
| `text` | Return the board in `text`: a dot for an empty cell, uppercase letters for locked stones, lowercase letters for the falling pair. |
| `save` | Return the ruleset version, initial conditions, and action history in `journal`. |
| `load` | Accept a `journal`. Replace the current game only if every action can be replayed under that ruleset version. |
| `end` | Return `ended: true` and close the session. |

Successful update and observation responses contain `ok: true`, `version`, `seed`, `snapshot`, `legal`, and `events`. The `text`, `save`, and `end` operations return the special responses described above. Errors contain `ok: false` and `error`. An illegal action consumes no tick and adds nothing to the journal.

In a snapshot, `board` contains rows from top to bottom; `0` is an empty cell. In `active`, `x` and `y` locate the top stone, and `stones` lists the top stone first. `landing_y` is the row the top stone would reach on a hard drop from its current position. When `over` is true, both `active` and `landing_y` are null. `interval` is the gravity interval in ticks; `gravity_in` counts down to the next gravity step.

When a pair locks, events arrive in this order: `locked`, zero or more `clear` waves, then `spawned` or `game_over`. Each `clear.cells` entry is a unique `[x,y]` coordinate **before that wave clears**. The event's `points` field counts only that wave.

## Save, restore, and run scenarios

```sh
cli=target/release/echo-well
printf '%s\n' '{"op":"new","seed":8}' '{"op":"step","action":"left"}' '{"op":"save"}' \
  | "$cli" stdio | tail -1 | jq '.journal' > saved.json
"$cli" replay saved.json
jq -c '{op:"load",journal:.}' saved.json | "$cli" stdio
"$cli" scenario scenarios/cascade.json
"$cli" batch search 10000 32 160 3
```

`replay` prints the final observation and exits. To continue playing from a saved state, send `load` to a running stdio or WebSocket session. When passing large seeds from JavaScript or another client, use a representation that preserves integer precision. Automatically generated seeds fit in 52 bits.

The [chain scenario](../scenarios/cascade.json) uses normal actions to create a two-wave chain with a vertical and a horizontal clear for 90 points. Each scenario step contains a `request` and an `expect` object that maps JSON Pointers to expected response values. A mismatch exits with status 1. The [journal for the same position](../scenarios/cascade-replay.json) also serves as a compatibility fixture for ruleset version 1.

`batch` takes a strategy, starting seed, game count, cap on pairs per game, and number of stone types, in that order. Strategies are `random`, `heuristic`, and `search`. The response includes per-game results in `runs` and aggregates in `summary`. Reaching the cap is not a game over.

## Expedition (experimental run contract)

Use `{"op":"new_run","seed":8}` to start a three-stage expedition. Omitting the seed generates one. The ordinary `new` operation still starts a classic game. Both modes work over stdio and WebSocket.

Expedition observations use version `echo-expedition/1` and add a `run` object. Its `stage` is one-based. The ordinary `snapshot` describes the current well; its tick, score, placed count and piece IDs restart at each stage. `run.target` and `run.limit` are the score goal and pair budget. After resolving all waves of a lock, reaching the goal takes precedence over the pair limit or a blocked entrance. A fresh well receives its own deterministic draw stream, independent of earlier play duration or reward choices.

- `playing`: send standard puzzle actions. The objective judges the settled board, not an intermediate wave.
- `reward`: the stage is frozen. Pick one ID from `run.offers` using, for example, `{"op":"choose_reward","stage":1,"reward":"spool"}`. It is granted once. Wrong-stage, duplicate and unoffered choices fail without changing the journal. The new stage starts immediately.
- `won` or `lost`: the run is finished. `run.summary` records a result per completed stage (score, pairs placed and outcome: target reached, entrance blocked or pair limit); `owned` records the chosen rewards in order. There are no legal puzzle actions outside `playing`. Use the run phase, not the puzzle's `over` flag, to detect a finished stage. `advance` uses stage-local time and stops at the stage boundary.

The three trial rewards are `spool` (the top stone is copied to the bottom on every third generated pair, including pairs the preview shows), `seams` (an echo can also run along either diagonal) and `triads` (three identical stones in a row or column also clear). Matched cells form one union per wave. Classic scoring counts each cleared stone once. No reward or permanent upgrade leaks into a new run or a classic game.

`save` returns a journal with `version:"echo-expedition/1"`, `seed`, and `inputs`: the accepted `step` and stage-qualified `choose_reward` requests in order (`advance` expands into waits). Pass it to `load` or the same `replay` CLI. Both reconstruct pending offers, acquired effects and the current board; rejected or stale input during restore leaves the original session untouched. Classic journals retain their original shape and version.

## Compare builds

Run `target/release/echo-well experiment` to emit a JSON report from matched development and holdout seeds. It includes reachable positions with candidate commands and their immediate gains under different rules, single-well comparisons for every combination of the three modifiers, and real expeditions with fixed or random reward priorities. The piece supply and reward draft affect different decisions. A better score under one board policy does not prove that a build is optimal or more enjoyable.
