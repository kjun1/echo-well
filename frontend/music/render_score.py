"""Render Pleatwake's original instrumental, Slipstream, without sampled recordings."""

from array import array
import math
from pathlib import Path
import random
import struct
import subprocess
import tempfile
import wave


def render(output: Path) -> None:
    """Compose a looping stereo arrangement and encode it as Vorbis.

    Args:
        output: Destination for the Ogg file. The game plays this pre-rendered asset.

    Raises:
        subprocess.CalledProcessError: If the optional authoring tool ffmpeg cannot encode it.
    """
    rate = 24000
    beat = 60 / 124
    bars = 16
    samples = round(rate * beat * 4 * bars)
    left = array("f", [0]) * samples
    right = array("f", [0]) * samples
    noise = random.Random(927)
    chords = [(50, 57, 60, 64, 65), (46, 53, 57, 60, 62),
              (43, 50, 53, 57, 58), (45, 52, 55, 59, 62)]

    def note(start: float, duration: float, midi: int, level: float, voice: str, pan: float) -> None:
        """Mix one synthesized note or percussion hit, wrapping tails across the loop.

        Args:
            start: Onset in quarter-note beats.
            duration: Length in seconds.
            midi: Pitch for tonal voices.
            level: Linear mix level.
            voice: Instrument name.
            pan: Stereo position from zero (left) to one (right).
        """
        first = round(rate * start * beat)
        freq = 440 * 2 ** ((midi - 69) / 12)
        prev = 0.0
        lg, rg = math.sqrt(1 - pan), math.sqrt(pan)
        for i in range(round(duration * rate)):
            t = i / rate
            ph = math.tau * freq * t
            env = min(1, t / 0.006) * min(1, (duration - t) / 0.03)
            if voice == "keys":
                value = math.sin(ph + 1.1 * math.exp(-8*t) * math.sin(ph * 2))
                value = (value + 0.19 * math.sin(2.003*ph)) * math.exp(-4.8*t)
            elif voice == "bass":
                value = (math.sin(ph) + 0.19*math.sin(2*ph)) * math.exp(-3*t)
            elif voice == "glint":
                value = (math.sin(ph) + 0.25*math.sin(2.98*ph)) * math.exp(-6*t)
            elif voice == "kick":
                value = math.sin(math.tau * (45*t + 1.9*(1-math.exp(-36*t)))) * math.exp(-16*t)
            else:
                n = noise.uniform(-1, 1)
                bright = n - prev
                prev = n
                value = bright * math.exp(-t*(46 if voice == "hat" else 26))
                if voice == "rim":
                    value = value*.44 + math.sin(1190*t) * math.exp(-35*t)
            k = (first + i) % samples
            left[k] += level * value * env * lg
            right[k] += level * value * env * rg

    for bar in range(bars):
        base = bar * 4
        chord = chords[(bar // 2) % 4]
        for when in ([0, 2.72] if bar % 2 == 0 else [0, 1.78, 3.45]):
            note(base+when, .23, 36, .58, "kick", .5)
        for when in (1.01, 3.012):
            note(base+when, .17, 38, .25, "rim", .55)
        for step in range(8):
            if step != 4:
                note(base+step*.5+(0.061 if step%2 else 0), .085,
                     0, .052 if step%2 else .033, "hat", .24 if step%3 else .78)
        for when, pitch in [(0.04, chord[0]-12), (1.58, chord[1]-12), (2.86, chord[0]-12)]:
            note(base+when, .38, pitch, .30, "bass", .48)
        for when, level in [(.55,.115), (2.32,.085), (3.59,.055)]:
            for j, pitch in enumerate(chord[1:]):
                note(base+when+j*.009, .81, pitch, level, "keys", .20+j*.19)
        if bar % 2:
            for j, when in enumerate([.25, 1.68, 2.51]):
                note(base+when,.60,chord[(bar+j)%4+1]+12,.069,"glint",.68)
                note(base+when+.48,.48,chord[(bar+j)%4+1]+12,.017,"glint",.22)

    with tempfile.TemporaryDirectory() as folder:
        wav = Path(folder) / "mix.wav"
        pcm = bytearray(4 * samples)
        for i in range(samples):
            struct.pack_into("<hh", pcm, 4*i, round(28500*math.tanh(left[i])),
                             round(28500*math.tanh(right[i])))
        with wave.open(str(wav), "wb") as stream:
            stream.setparams((2, 2, rate, samples, "NONE", "not compressed"))
            stream.writeframes(pcm)
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(wav),
                        "-c:a", "libvorbis", "-q:a", "4", "-metadata", "title=Slipstream",
                        str(output)], check=True)


if __name__ == "__main__":
    render(Path(__file__).with_name("slipstream.ogg"))
