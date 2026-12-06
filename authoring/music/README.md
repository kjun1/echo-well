# Pressure Map

[Pressure Map](pressure-map.mmp) is Pleatwake's **32-bar battle loop at 132 BPM**. The arrangement starts from a two-bar kick, clap, hat and bass pocket. A four-bar electric-piano phrase and one short organ hook sit on top. The sections change by dropping and returning parts, not by continually changing the tune. The game [plays the complete loop](../../frontend/assets/audio/battle.ogg); its beat does not determine input windows, forecasts or combat results.

## Open and render

Use **`just edit-music`** to open the native song in LMMS 1.2.2. **`just music-export`** renders the music and separate [cue session](../sfx/loom-signals.mmp) through LMMS and encodes the game audio with FFmpeg. Keep the [sample directory](samples/) beside the score. Both commands start LMMS from the score's directory: this version searches its sample libraries and then its **process working directory**, not automatically the directory of the opened document. Keep new sample paths relative to this checkout.

The original arrangement uses licensed [drums](samples/drums/README.md), [keys](samples/keys/README.md) and [pizzicato bass](samples/bass/README.md). The [recording credits](samples/CREDITS.txt) identify their authors, modifications, and licenses. Include these credits with listening copies, including MP3 or FLAC. The sample licenses and the [project copyright notice](../../LICENSE) apply to different material.

## Play the pocket

The table uses zero-based sixteenth-note slots: **0** is beat 1, **4** is beat 2, **8** is beat 3, and **12** is beat 4. The tempo does not move. The beat has 48 LMMS ticks; its four sixteenths land at **0, 14, 24, 38**. That 14:10 subdivision swings the sixteenths while keeping the eighths straight. Velocities and gates repeat exactly with the phrase.

| Part | Bar A | Bar B |
| --- | --- | --- |
| Center kick | 0, 10 | 0, 6, 10 |
| Clustering handclap | 4, 12 | 4, 12 |
| Closed bronze hat | 2, 6, 10, 14 | Same |
| Sub | 2: D1, 7: A1, 12: C2 | 2: D1, 7: A1, 12: D2 |
| Pizzicato | Doubles just the sub's last attack | Same, following its changed pitch |

The kick leaves room before the sub enters. The straight claps stay fixed. The bowed or shaken fillers, ghost-snare pickups and constantly shifting melodic answers of the previous arrangement are not part of this pocket.

## Add harmony, then the hook

The Wurlitzer plays a two-bar **push / hinge** rhythm over a four-bar chord phrase. In bar A a clipped upper shell anticipates the beat-2 clap at slot **3**, the full chord accents **6**, and a short cut at **11** leaves the beat-4 clap clear. In bar B the same pickup at **3** leads to a longer full answer at **9**. Gates are **1/2/1** and **1/3** sixteenths. None of these attacks doubles the organ hook at 2, 8, or 10.

The full voicings, in order, are **F3–C4–E4–A4 → F3–B3–E4–A4 → E3–B3–D4–G4 → F3–B3–E4–A4**. The clipped shell uses the upper three notes of the same chord. Greg Sullivan's sampled Wurlitzer EP200 changes timbre with velocity. Its **Keys only / pickup, accent, cut** automation lane also sets the piano track fader in the intervening rests: 40% for the pickup, 66% for the full accent, 48% for the bar-A cut. The piano's close-room bus leaves the organ's room unchanged. To change this gesture, edit the notes and the paired pressure clip together, then check the actual rendered attack and decay rather than inferring accents from MIDI velocity.

The organ has just one four-bar phrase. In bar 1 it plays **A4–C5–A4** at slots 2, 8 and 10, then rests through bar 2. In bar 3 it plays **A4–C5–G4** with the same rhythm and gates; bar 4 is silent. There is no second lead or ornament between phrases.

| Bars | What changes |
| --- | --- |
| 1–8 · Pocket | Establish drums, bass and piano. No melody yet. |
| 9–16 · Thread | Add the organ phrase twice. |
| 17–24 · Clearing | Keep kick, clap and sub. The piano rests for four bars, then comes back alone over the groove. Hat, pizzicato and organ stay out throughout the section. |
| 25–32 · Return | Bring back the Thread section without embellishing its second statement. |

The **only fill** comes at bars 16 and 32: two equally accented dry snare strikes at slots 12 and 13 replace the normal clap, bass/pizzicato answer and last hat. Nothing new is triggered in the final eighth. Listen for the clear space after the pair of strokes, not a roll into the next downbeat.

## Check changes by ear

In the Song Editor, first audition tracks 1–5 by themselves; the A/B pocket should stand without the piano. Add track 6 (Wurlitzer), then track 7 (organ) in bars 9–16. Is the same motif still recognizable after its rest? Only then unmute track 8 (boundary snare) and check whether both transitions warrant it. Compare at the same playback level, including in mono, then try the game with its warning, parry and victory cues. A clean meter does not settle whether a loop stays pleasant over repeated battles.
