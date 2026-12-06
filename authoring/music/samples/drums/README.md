# Pressure Map: drum one-shots

These seven samples are edited derivatives of two independent CC0 libraries, not recordings made by the game team. The song arrangement, sampler patches, and mix are separate from the upstream recordings.

| Sample | Source | Role |
| --- | --- | --- |
| `loom-kick.wav` | FreePats, Kick04 | Short electronic kick; its swept low tail leaves room for the bass between syncopations. |
| `seam-snare.wav` | FreePats, Snare09 | Dry electronic snare center. |
| `split-clap.wav` | FreePats, Clap01 | Backbeat layer with a clustered attack and a wider noise tail than the snare. |
| `hat-tip.wav` | VCSL, Hi-Hat Cymbal | Light closed acoustic hat, mid microphone. |
| `hat-slush.wav` | VCSL, Hi-Hat Cymbal | Loose hit on the same cymbal; trimmed before the room tail overtakes the next hat. |
| `seed-shake.wav` | VCSL, Shaker, Small | Real downstroke, alternate take 2; a softer onset than the hat. |
| `hem-stick.wav` | VCSL, Snare Drum, Rope Tension | Recorded side stick at medium velocity; a distinct transient for ghost notes. |

**FreePats.** Roberto created the [Synthesizer Percussion library](https://github.com/freepats/synthesizer-percussion/blob/39bbabce8e0e10aa259d5d94fca329f668733185/README.md) with Yoshimi and Geonkick and edited the sounds in Audacity. Version 2022-07-18, commit `39bbabce8e0e10aa259d5d94fca329f668733185`. Its [publisher's license](https://github.com/freepats/synthesizer-percussion/blob/39bbabce8e0e10aa259d5d94fca329f668733185/LICENSE) is CC0 1.0.

**Versilian Community Sample Library (VCSL).** Versilian Studios LLC and VCSL contributors released the [library](https://github.com/sgossner/VCSL/blob/c1ea7bcc3c7309650ab0da9d15c9cd1fbc4a4c7e/README.md) under the [CC0 1.0 dedication](https://github.com/sgossner/VCSL/blob/c1ea7bcc3c7309650ab0da9d15c9cd1fbc4a4c7e/LICENSE). The four acoustic hits come directly from commit `c1ea7bcc3c7309650ab0da9d15c9cd1fbc4a4c7e`.

Both upstream license files contain the same [CC0 legal code](CC0-1.0.txt), SHA-256 `a2010f343487d3f7618affe54f789f5487602331c0a8d03f49e9a7c547cf0499`. The source recordings can be modified and redistributed, including as individual files and in a commercial product, under the terms of that dedication. The third-party samples and this notice do not change the license of the game.

## Preparation

[SOURCES.json](SOURCES.json) identifies the exact upstream **file** and SHA-256, committed WAV SHA-256, and trim/fade/peak settings for each entry. The upstream FLAC or WAV was decoded, mixed to mono and resampled to 44.1 kHz, then trimmed to the indicated range. A 16-sample half-cosine onset fade avoids hard trim clicks. Each tail has the specified half-cosine fade, followed by peak scaling and signed 16-bit PCM quantization. The closed and loose hat trims omit the first 6 ms of pre-hit audio. No loop, synth replacement, or proprietary sample-pack source is mixed into these files.

Use the samples as one-shots rather than treating the filenames as chromatic keys. On LMMS AudioFileProcessor, playing the track's base note preserves the recorded speed; phrase-specific pitch shifts, envelopes, level, swing and stereo placement belong in the editable song.
