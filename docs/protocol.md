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
