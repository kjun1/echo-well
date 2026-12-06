# How to play Echo Well

Guide a falling pair so that two matching shapes **sandwich one different shape**, in a row or a column. **○ △ ○ clears all three stones; ○ ○ ○ stays.** If the floor already has ○ △ side by side, flip the falling pair so a circle is on the bottom, then drop it just to their right.

## Start a game

Extract the Linux x86_64 archive and run this command from the extracted directory:

```sh
./play.sh
```

The game and Godot are included; no development tools are needed. You need a Linux desktop with glibc 2.34 or newer, `libgcc_s.so.1`, and support for Godot's Compatibility renderer.

The board starts paused. Press **Enter** for **Classic**, an open-ended game for a high score, or **E** for **Expedition**, a three-stage challenge where rewards change your supply or how stones clear. Both choices are also clickable. The outline shows where the falling pair would land; the preview shows the pair that comes next. You can also click the controls below the board.

| Key | Action |
| --- | --- |
| ← / → or A / D | Move one column left or right |
| ↑, W, or X | Flip the pair: swap its top and bottom stones |
| ↓ or S | Drop one row, or lock if the pair cannot move down |
| Space | Drop straight to the landing outline and lock |
| P or Esc | Pause or resume |
| R | Restart the current mode with a fresh sequence of pairs |
| M | Mute or unmute |

## Expedition

Hit each stage's score target within its pair limit. The right panel shows your progress against both numbers. If the entrance fills up or you run out of pairs before hitting the target, the expedition ends. A clear on the last pair still counts.

After the first and second stages, the clock stops. Pick a reward with its number key, or click it. The next stage starts with an empty well, zero stage points and **all the rewards you have picked so far**.

| Reward | How it changes play |
| --- | --- |
| Twin Spool | Every third pair has two matching stones. Plan for the pair as a unit rather than relying on a flip. |
| Seams | Matching ends can also echo along a diagonal. Look across neighboring columns at different heights. |
| Triads | Three identical stones in a row or column clear as well. A stack that would stay put in Classic can now start a chain. |

Clear all three stages to win. The result screen shows each stage's score and pairs used. **Enter** starts another expedition. To switch modes, pause and click the other mode, or press **C** for a new Classic game or **E** for a new Expedition. You can also switch at a reward or result screen. Starting another game discards the current one.

## Chains and scoring

All echoes formed at the same time clear in one wave. If two echoes cross, their shared stone counts once. The stones above a clear fall into the gaps. If that makes another echo, the chain continues: each stone is worth **10 points in the first wave, 20 in the second, 30 in the third**, and so on.

The fall speed increases every 10 pairs you place until it reaches its maximum after 80. Keep the top two cells of the **third column from the left** open: if the next pair cannot enter after all clears finish, the game ends. Dropping quickly earns no points by itself. Look for the pattern the stones will make *after* they fall.

Closing the window also stops the local server. Your Classic high score and sound preference are saved in Godot's user data. To record or replay a game, use the bundled CLI: `bin/echo-well --help` lists its commands, and `bin/echo-well replay scenarios/cascade-replay.json` replays the included Classic chain.
