# Pressure Map — sampled ensemble

[Pressure Map](pressure-map.mmp) is an original 48-bar, D-Dorian two-step instrumental at **132 BPM**. The reed hook rises from A to C, dips to B, and reaches E. Short drawbar replies answer the reed; Wurlitzer voicings and bass change underneath them. The imported [battle stream](../../frontend/assets/audio/battle.ogg) is the complete 192-beat loop. No musical clock drives input, damage, or enemy intent.

## Open or render the session

From the repository root, run **`just edit-music`** for the editable LMMS 1.2.2 song or **`just music-export`** to bounce the music and cue sessions. Keep the [samples directory](samples/) beside the score. In LMMS 1.2.2, AudioFileProcessor and SF2 Player look for relative paths in the user's sample library, then the factory library, then the **process's working directory**. The project's commands launch the DAW from the score directory so the bundled instruments work in a relocated checkout. If launching the DAW manually, change to `authoring/music` first. Keep new instrument references relative and avoid a conflicting `samples/…` entry in a personal LMMS library. The exporter checks for missing checkout files before rendering.

[Recording credits](samples/CREDITS.txt) identify the rights holders, adaptations, and licenses. Source files and their provenance are organized into [drums](samples/drums/README.md), [keys and bowed air](samples/keys/README.md), and [pizzicato bass](samples/bass/README.md). The source recordings keep their respective licenses; the project's [copyright notice](../../LICENSE) applies separately to its original material.

## Groove, harmony and form

Every quarter has 48 native ticks. Sixteenth slots sound at **0, 14, 24, 38** rather than 0, 12, 24, 36: the eighth stays straight while its two sixteenths divide 14:10 (58.33%). In bar 1 the kick hits ticks 0 and 120, clap 48 and 144, bass 24/86/110/144/182, and keys 38/96/158. The recorded clap has its own clustered transient; the sequencer does not stagger extra off-grid notes to imitate it.

| Bars | What to look for in the Song Editor |
| --- | --- |
| 1–8 · Head | The first call enters over a short house kick and offbeat sub. The Wurli plays F3–C4–E4–A4 over Dm9; C moves to B over G13 while the other voices stay. |
| 9–16 · Traverse | Pickups in the dry snare and shaker contrast with longer chord releases; the bass moves through B and B-flat on the approach to E half-diminished and A altered. |
| 17–24 · Lee | The beat opens up. Pizzicato answers without a doubled electronic bass underneath the bridge pickups. A few longer bowed upper notes occupy the holes between phrases. |
| 25–32 · Exchange | A descending variant of the head trades places with the organ. The Wurli alternates clipped shells and longer upper extensions instead of holding every note for the same duration. |
| 33–40 · Lift | A higher return voices Dm9 as A3–C4–E4–F5. Firmer chord attacks, a closer snare/clap pairing, and open-tip cymbal contrasts raise the intensity. |
| 41–48 · Homeward | Fingered bass accents return under the descent. The turn from E half-diminished to suspended/altered A leaves space before the opening D downbeat. |

## Instruments and mix

- **Drums:** Seven actual one-shots in AudioFileProcessor. The FreePats kick and clustered clap anchor the center. A dry snare supplies quieter ghost notes and selected backbeat layers. Closed and loose strokes of the same VCSL cymbal, a shaker, and side stick each have a rhythmic role, pan, and gate. The loose stroke is released by the next closed-hat slot; the two are not layered continuously.
- **Keys:** Greg Sullivan's recorded Wurlitzer EP200 in SF2 Player, bank 0/program 0. The lane's MIDI base velocity is explicitly 100. The written attacks reach the soft, medium, and firm source layers (1–53, 54–92, 93–127). Lower chord voices often lift before the upper extension. The FreePats sampled organ uses the C4 root (MIDI 60), shorter answer stabs, and a brighter upper response on a separate return.
- **Bass and air:** The undetuned synth sub stays mono and dry. A high-passed VSCO pizzicato recording, mapped at sounding D2/MIDI 38, supplies a fingered upper attack on selected phrases. Bowed air appears only in the bridge and twice in the return. The original reed remains a contrasting lead. The previous synthesized kit, electric-key stand-ins, and continuous upper-bass patch are not in the session.
- **Space:** The kick/clap bus sums to mono. Upper percussion is panned; the Wurli's chord voices spread across the image. A modest dark room on the comping bus and a low-feedback eighth-note delay on the upper answer/air group provide depth. Neither touches the main sub or the master.

The [separate battle cue session](../sfx/loom-signals.mmp) runs at 120 BPM. It contains the Thread Catch bank/parry, anticipation signal, knockout accent, and original D-minor/add9 victory answer. The game can duck the 132 BPM backing beneath them; neither song needs to wait for the other's grid.
