# Loom signals

Open [loom-signals.mmp](loom-signals.mmp) in LMMS 1.2.2 with `just edit-sfx`. The Song Editor uses one 4/4 bar per cue at 120 BPM. [cues.tsv](cues.tsv) maps the game ID to its zero-based bar and exported length. The effects are original patches and notes made with stock LMMS instruments; no samples or music clips are embedded in these cues.

| Cue | LMMS bar | Sound and purpose |
| --- | ---: | --- |
| `edge_bank` | 13 | Two short rising wire notes: a qualifying straight Cut has stored Edge. |
| `edge_spend` | 14 | A descending shear and a short lower impact: a later Cut has spent Edge for damage. |
| `dew_bank` | 15 | A rounded high-to-low bead, with a longer ring: a Bloom clear has gathered Dew, including at full HP. |
| `dew_spend` | 16 | Two lower hollow strokes and an upper glint: the stored Dew has powered a strike. |

Run `just sfx-export edge_bank edge_spend dew_bank dew_spend` after editing these bars. It bounces the cue session and writes only the named WAVs to the game. An unknown ID fails rather than silently re-exporting everything. Use `just music-export` for an intentional full music-and-SFX rebuild. The underlying LMMS noise attacks can vary between renders.

The UI plays cues from resolved battle effects. Readiness and spending also need distinct visual and text feedback; cue duration is not a gameplay clock.
