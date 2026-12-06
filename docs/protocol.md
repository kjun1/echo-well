# Headless play

Run `pleatwake stdio` for one JSON request per line or `pleatwake serve 8765` for local WebSockets (port 0 picks a free port). The window uses the same battle as the CLI. Each connection owns one run.

```jsonl
{"op":"new","seed":42}
{"op":"snapshot"}
{"op":"step","action":"left"}
{"op":"step","action":"hard_drop"}
```

The seed is optional. A successful reply contains `version`, `seed`, `snapshot`, `legal` and `events`. The board is in screen order: top row first, 0 empty, 1 Cut, 2 Fold, 3 Bloom. A pair's first tile is on top. Send an action from `legal`; the game window sends `wait` while unpaused if there is no input. Actions consume simulation time; observations do not.

After a victory, inspect `snapshot.offers`. Send `{"op":"choose_reward","battle":1,"reward":"ID_FROM_OFFER"}` with the current battle number and one offered ID. The chosen edit changes the deck used to supply the next fight. The updated snapshot is authoritative, including the next pair, HP and enemy intent. Rejected inputs return `{"ok":false,"error":"..."}` and do not change the fight. Start another run with `new`; close stdin or the socket to exit.
