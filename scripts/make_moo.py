"""The cow's moo (D33), written to assets/moo.wav.

An animal is a voice, which no preset or layer of the engine's synthesizer is
(its docs/sound-design.md): its pitched voices hold one pitch or only fall. So
the moo is made here as a voice is, a source and a filter:

- the source: the cow's vocal folds, a buzz of harmonics falling in level by
  about 1/n^0.9, its fundamental thinned, its pitch rising from 112 Hz to 138 Hz as the moo opens, then
  sagging to 92 Hz, with a slow vibrato and a drift of jitter, and a little of
  the half pitch under it, the rasp of a big throat;
- the filter: the mouth, formants that move from a closed, nasal "mmm" (one
  low formant at 260 Hz) to an open "ooo-aah" (F1 520 Hz, F2 900 Hz, F3 2300 Hz)
  and close again at the end, "mmmOOOOooom";
- breath: noise through the same mouth, more of it at the end;
- the level: a swell of 0.18 s, held, and a fall of 0.35 s.

Python's standard library alone, seeded, so it writes the same bytes each run.
Run it again after a change: `python scripts/make_moo.py`. The WAV file is the
game's asset; this script is no part of its build. `cargo sim sound moo` reads
what it is made of.
"""

import math
import random
import struct
import sys
import wave
from pathlib import Path

RATE = 44_100
SECONDS = 1.35
# The energy the sfxr moo had, in dB, as `cargo sim sound` reads it: the mean
# square of the samples.
ENERGY_DB = -19.8
PEAK_MOST = 0.9
SEED = 7
# How fast the harmonics fall, 1/n^TILT, and how much of the fundamental is left.
TILT = 0.9
FUNDAMENTAL = 0.3
# The rasp at half the pitch, the vibrato (its depth and rate) and the jitter.
RASP = 0.12
VIBRATO = (0.012, 5.2)
JITTER = 0.01
# The lips' radiation: y = x - RADIATION * x before, a lift of the highs by
# about 6 dB an octave. 0 leaves it out.
RADIATION = 0.0
# The highest harmonic, in hertz.
TOP_HZ = 5_000
HARMONICS = 40
# The chest: the sound before the lips through a low-pass at CHEST_HZ, added
# back at this level, so the radiation's lift of the highs keeps the low end.
CHEST = 0.0
CHEST_HZ = 300
# A rougher voice: each period of the folds at a level within SHIMMER, and
# PULSE_BREATH of the breath puffed with each period rather than steady.
SHIMMER = 0.0
PULSE_BREATH = 0.0
# Each formant's bandwidth times this: wider is less of a narrow honk.
BANDWIDTH = 1.0
# A field: copies later, quieter and duller, each (seconds, level, low-pass Hz):
# the ground, then trees round the clearing.
ROOM = []


def smooth_steps(points, t):
    """The value at `t` of a curve through `points`, [(time, value)], eased."""
    if t <= points[0][0]:
        return points[0][1]
    for (t0, v0), (t1, v1) in zip(points, points[1:]):
        if t <= t1:
            x = (t - t0) / (t1 - t0)
            x = x * x * (3 - 2 * x)
            return v0 + (v1 - v0) * x
    return points[-1][1]


# The pitch of the folds, in hertz, over time.
PITCH = [(0.0, 112), (0.22, 138), (0.45, 132), (0.95, 108), (1.35, 92)]
# How open the mouth is, 0 a closed "mmm", 1 an open "aah".
OPEN = [(0.0, 0.0), (0.12, 0.05), (0.38, 1.0), (0.85, 0.85), (1.15, 0.25), (1.35, 0.0)]
# The level of the whole.
LEVEL = [(0.0, 0.0), (0.18, 1.0), (0.95, 0.9), (1.35, 0.0)]
# How much breath, as a share of the voice.
BREATH = [(0.0, 0.05), (0.9, 0.06), (1.35, 0.16)]

# The mouth's formants, (hertz, bandwidth, level), closed in "mmm" and open.
CLOSED = [(260, 90, 1.0), (1000, 300, 0.05), (2400, 400, 0.02)]
OPEN_MOUTH = [(520, 110, 1.0), (900, 140, 0.55), (2300, 260, 0.12)]


def formants(opening):
    """The mouth at an opening: each formant (hertz, bandwidth, level)."""
    return [
        tuple(c + (o - c) * opening for c, o in zip(shut, wide))
        for shut, wide in zip(CLOSED, OPEN_MOUTH)
    ]


class Resonator:
    """A two-pole resonator, a formant: its gain at its pitch is about 1."""

    def __init__(self):
        self.y1 = self.y2 = 0.0
        self.a1 = self.a2 = self.g = 0.0

    def tune(self, hz, bandwidth):
        r = math.exp(-math.pi * bandwidth / RATE)
        theta = 2 * math.pi * hz / RATE
        self.a1 = 2 * r * math.cos(theta)
        self.a2 = -r * r
        self.g = (1 - r * r) * math.sin(theta)

    def step(self, x):
        y = self.g * x + self.a1 * self.y1 + self.a2 * self.y2
        self.y2, self.y1 = self.y1, y
        return y


def moo():
    rng = random.Random(SEED)
    count = int(SECONDS * RATE)
    # Jitter: a slow drift of the pitch, noise smoothed over about 60 ms.
    drift, target = 0.0, 0.0
    phase = 0.0
    harmonics = HARMONICS
    mouth = [Resonator() for _ in CLOSED]
    breath_mouth = [Resonator() for _ in CLOSED]
    before = 0.0
    chest = 0.0
    chest_share = 1.0 - math.exp(-2 * math.pi * CHEST_HZ / RATE)
    period, loud = 0, 1.0
    out = []
    for i in range(count):
        t = i / RATE
        if i % 2_646 == 0:
            target = rng.uniform(-1.0, 1.0)
        drift += (target - drift) * 0.0004
        vibrato = VIBRATO[0] * math.sin(2 * math.pi * VIBRATO[1] * t) * min(1.0, t / 0.4)
        f0 = smooth_steps(PITCH, t) * (1.0 + vibrato + JITTER * drift)
        phase += 2 * math.pi * f0 / RATE
        if SHIMMER and int(phase / (2 * math.pi)) != period:
            period = int(phase / (2 * math.pi))
            loud = 1.0 + SHIMMER * rng.uniform(-1.0, 1.0)
        if i % 64 == 0:
            shape = formants(smooth_steps(OPEN, t))
            for res, (hz, bw, _) in zip(mouth, shape):
                res.tune(hz, bw * BANDWIDTH)
            for res, (hz, bw, _) in zip(breath_mouth, shape):
                res.tune(hz, bw * 1.6 * BANDWIDTH)
            levels = [lv for (_, _, lv) in shape]
        # The folds: harmonics up to 5 kHz, and the rasp at half the pitch.
        top = min(harmonics, int(TOP_HZ / f0))
        source = 0.0
        for n in range(1, top + 1):
            source += math.sin(n * phase) / n**TILT
        # The fundamental thinned, as an open throat's is, so the mouth carries
        # the moo on small speakers.
        source -= (1.0 - FUNDAMENTAL) * math.sin(phase)
        source += RASP * math.sin(0.5 * phase + 0.6)
        source *= loud
        noise = rng.uniform(-1.0, 1.0) * smooth_steps(BREATH, t) * 6.0
        if PULSE_BREATH:
            noise *= 1.0 - PULSE_BREATH + PULSE_BREATH * 2.0 * max(0.0, math.cos(phase))
        voice = sum(lv * res.step(source) for lv, res in zip(levels, mouth))
        air = sum(lv * res.step(noise) for lv, res in zip(levels, breath_mouth))
        sound = voice + air
        lips = sound - RADIATION * before
        before = sound
        if CHEST:
            chest += (sound - chest) * chest_share
            lips += CHEST * chest
        out.append(lips * smooth_steps(LEVEL, t))
    return in_field(out)


def in_field(dry):
    """The sound with the copies of `ROOM` after it, each through a low-pass."""
    if not ROOM:
        return dry
    wet = dry + [0.0] * int(max(at for at, _, _ in ROOM) * RATE + 0.3 * RATE)
    for at, level, hz in ROOM:
        delay, share, low = int(at * RATE), 1.0 - math.exp(-2 * math.pi * hz / RATE), 0.0
        for i, s in enumerate(dry):
            low += (s - low) * share
            wet[i + delay] += level * low
    return wet


def scaled(samples):
    """To the energy, held under the peak."""
    mean_square = sum(s * s for s in samples) / len(samples)
    gain = math.sqrt(10 ** (ENERGY_DB / 10) / mean_square)
    peak = max(abs(s) for s in samples) * gain
    if peak > PEAK_MOST:
        gain *= PEAK_MOST / peak
        print(f"held under a peak of {PEAK_MOST}", file=sys.stderr)
    return [s * gain for s in samples]


def write(path, samples):
    with wave.open(str(path), "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes(
            b"".join(struct.pack("<h", round(max(-1.0, min(1.0, s)) * 32_767)) for s in samples)
        )


if __name__ == "__main__":
    path = Path(__file__).resolve().parent.parent / "assets" / "moo.wav"
    write(path, scaled(moo()))
    print(f"wrote {path.name}")
