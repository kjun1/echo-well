# Pressure Map

Open [pressure-map.mmp](pressure-map.mmp) in LMMS 1.2.2 with `just edit-music`. This is an original, 48-bar two-step instrumental in 4/4 at 132 BPM. It centers on D minor with the B-natural color of D Dorian. The main phrase leaps from A to C, dips to B, then rises to E; a shorter, lower tine phrase answers it. This is a new composition, not a remaster of the earlier score.

## Where the groove sits

The Piano Roll uses **one swung sixteenth grid**. With 48 LMMS ticks per quarter, count a straight beat as `0, 12, 24, 36`; the sounding positions are `0, 14, 24, 38`. Each eighth is divided 14:10 (58.33% sixteenth swing). The eighth itself stays on time. Eighth-note swing would instead delay every second *eighth*: that is not used here. No lane has an independent random offset.

In bar 1 the kick falls on zero-based steps **0, 10** and the clap on **4, 12** (beats 2 and 4). Bass enters on **2, 7, 9, 12, 15**, keys on **3, 8, 13**. The odd steps share the same lateness, even when different instruments answer each other: bass step 7 is tick 86, keys step 13 is tick 158. Syncopation comes from selecting or omitting slots; velocity and articulation provide emphasis. The four quieter bridge measures omit the beat-2 clap rather than moving it.

| Bars | Section | What changes |
| --- | --- | --- |
| 1–8 | Head / brass horizon | The hook enters immediately. The bass states D; the reed and the tines trade phrases over rootless keyboard stabs. |
| 9–16 | Traverse / low reply | The tines take the high call. Shaker and drawbar answers fill gaps while the bass descends through B and B-flat on the approach to E half-diminished and A altered. |
| 17–24 | Lee / open water | B-flat major with a sharp eleventh opens a quieter bridge. The first four bars reduce kick and clap density; longer bass, keys, and two deliberate lead rests expose the harmony. |
| 25–32 | Exchange / cross-thread | The hook turns downward and changes instruments. A G-over-D color holds the bass in place before the harmony moves again. |
| 33–40 | Lift / full sail | The head returns higher, with different keyboard inversions, high sustained answers, and a busier upper kit. |
| 41–48 | Homeward / turn | B half-diminished and B-flat dominant lead back toward D. The last A-suspended bar changes to altered color, then leaves room for the next downbeat. |

The bass owns most roots. For Dm9 the keys play **F3–C4–E4–A4**; on G13 they keep F, E, and A while moving C down to B. In the return, **A3–C4–E4–F5** puts the minor third on top of the D harmony instead. The root change, common tones, and top line all matter; do not move a fixed chord shape behind every bass note.

## Mix and export

Fourteen native instrument lanes feed six mixer groups and the master. Kicker and two clap layers share a centered bus with a 0.5/0.5 stereo matrix. The sub is dry and undetuned; a quieter upper-bass layer supplies an attack that can survive small speakers. Closed hats, shaker, rim, open metal, and the keyboard voicing occupy different positions. The reed sits slightly left, and the tines and organ answer from the right. An eighth-note delay (~227 ms, low feedback) is confined to the upper answer group. There is no stereo widener on the master or sub.

Run `just music-export` to bounce the score and cue sessions through LMMS and encode the runtime streams with FFmpeg. [The battle stream](../../frontend/assets/audio/battle.ogg) is the complete looping composition. Its Godot import metadata is **132 BPM, 192 beats, 4 beats per bar**, with looping enabled. This metadata does not control attacks, gravity, input timing, or enemy intent.

The separate [cue score](../sfx/loom-signals.mmp) runs at 120 BPM. LMMS bars 8–9 contain the Thread Catch bank and parry. Bars 10–12 contain Forecast's warning, Unravel's defeat accent, and Landfall's D-minor/add9 victory response (bars 9–11 in the zero-based [cue map](../sfx/cues.tsv)). The game can duck the backing under a cue without changing either score's rhythm.

All instruments and MIDI notes were authored for Pleatwake with stock LMMS synthesis and effects, without external samples, commercial presets, VSTs, or lifted melodies. See the [project copyright notice](../../LICENSE) for rights. LMMS is an external authoring tool, not part of the distributed game.
