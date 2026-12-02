"""Cuts the cow's three moos (D35) from BigSoundBank's recordings into `assets/`.

    python scripts/cut_moos.py [FOLDER]

FOLDER holds BigSoundBank's `2383_cow-moos-3.wav`, `2384_cow-moos-4.wav` and
`2385_cow-moos-5.wav` (CC0, Joseph Sardin, bigsoundbank.com), by default the
engine's `out/animal-sounds/bigsoundbank`, where they were downloaded on
2026-12-01. Each is cut to its moo, faded in and out, scaled to the energy the
game's moo had, -18.5 dB as `cargo sim sound` reads it, and written as 16-bit
PCM at its own rate, 48 kHz, as `assets/moo_1.wav` to `moo_3.wav`.

Python's standard library alone. Run by hand and no part of the build: the WAV
files are the assets, in git. The same sources give the same bytes.
"""

import array
import math
import os
import sys
import wave

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.join(HERE, "..", "assets")
SOURCES = os.path.join(HERE, "..", "..", "..", "clanker-engine", "out", "animal-sounds", "bigsoundbank")
MOOS = ["2384_cow-moos-4.wav", "2385_cow-moos-5.wav", "2383_cow-moos-3.wav"]

ENERGY_DB = -18.5  # the old moo's, the squared samples summed over the rate
WINDOW = 0.01  # seconds of each step of the envelope
QUIET_DB = 45.0  # the moo is where the envelope is within this of its loudest
BEFORE = 0.02  # seconds kept before the moo starts
AFTER = 0.06  # and after it ends
FADE_IN = 0.08
FADE_OUT = 0.12
LONGEST = 1.9  # every sound of the game lasts under 2 s (tests/sound.rs)


def read(path):
    """The samples of a mono or multichannel WAV file of 16 or 24 bits, as floats
    from -1 to 1, channels averaged, and its rate."""
    with wave.open(path, "rb") as f:
        width, channels, rate = f.getsampwidth(), f.getnchannels(), f.getframerate()
        raw = f.readframes(f.getnframes())
    if width == 2:
        ints = array.array("h", raw)
        full = 32768.0
    elif width == 3:
        ints = [int.from_bytes(raw[i : i + 3], "little", signed=True) for i in range(0, len(raw), 3)]
        full = 8388608.0
    else:
        raise ValueError(f"{path}: reads 16 or 24 bits, not {width * 8}")
    frames = len(ints) // channels
    return [sum(ints[i * channels + c] for c in range(channels)) / channels / full for i in range(frames)], rate


def cut(samples, rate):
    """The moo: from just before the envelope first comes within QUIET_DB of its
    loudest to just after it last does, at most LONGEST up to that end, faded
    at both ends."""
    step = int(rate * WINDOW)
    levels = []
    for i in range(0, len(samples) - step + 1, step):
        mean = sum(s * s for s in samples[i : i + step]) / step
        levels.append(10 * math.log10(mean) if mean > 0 else -200.0)
    floor = max(levels) - QUIET_DB
    loud = [k for k, level in enumerate(levels) if level > floor]
    start = max(0, loud[0] * step - int(rate * BEFORE))
    end = min(len(samples), (loud[-1] + 1) * step + int(rate * AFTER))
    # Each swells out of a quiet lead-in, up to a second of it, and stops at
    # its loudest: a moo too long gives up the start of its lead-in.
    start = max(start, end - int(rate * LONGEST))
    moo = samples[start:end]
    fade_in, fade_out = int(rate * FADE_IN), int(rate * FADE_OUT)
    for k in range(fade_in):
        moo[k] *= k / fade_in
    for k in range(fade_out):
        moo[-1 - k] *= k / fade_out
    return moo


def scaled(moo, rate):
    """The moo scaled to ENERGY_DB."""
    energy = 10 * math.log10(sum(s * s for s in moo) / rate)
    gain = 10 ** ((ENERGY_DB - energy) / 20)
    return [s * gain for s in moo]


def write(path, moo, rate):
    with wave.open(path, "wb") as f:
        f.setnchannels(1)
        f.setsampwidth(2)
        f.setframerate(rate)
        f.writeframes(array.array("h", (max(-32767, min(32767, round(s * 32767))) for s in moo)).tobytes())


def main(args):
    folder = args[0] if args else SOURCES
    for n, name in enumerate(MOOS, 1):
        samples, rate = read(os.path.join(folder, name))
        moo = scaled(cut(samples, rate), rate)
        out = os.path.join(ASSETS, f"moo_{n}.wav")
        write(out, moo, rate)
        peak = max(abs(s) for s in moo)
        print(f"moo_{n}.wav  from {name}  {len(moo) / rate:.2f} s  peak {peak:.2f}")


if __name__ == "__main__":
    main(sys.argv[1:])
