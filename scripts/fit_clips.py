"""Shortens the animals' recordings that run past the game's limit (D37).

Every sound of the game lasts under 2 s (tests/sound.rs). `sound_pick.py take`
writes a clip as long as it was cut, up to 3 s, so a birdsong taken whole can
run over. This keeps the first LONGEST seconds of each file named and fades the
last FADE of them out, in place. Python's standard library alone; run by hand
after a `take`, no part of the build:

    python scripts/fit_clips.py assets/bird_song_3.wav assets/bird_song_4.wav
"""

import array
import sys
import wave

LONGEST = 1.9
FADE = 0.15


def fit(path):
    with wave.open(path) as w:
        params = w.getparams()
        data = array.array("h", w.readframes(params.nframes))
    assert params.sampwidth == 2 and params.nchannels == 1, f"{path}: 16-bit mono only"
    rate = params.framerate
    keep = min(len(data), int(LONGEST * rate))
    if keep == len(data):
        print(f"{path}: {len(data) / rate:.2f} s, already under {LONGEST} s")
        return
    data = data[:keep]
    fade = int(FADE * rate)
    for i in range(fade):
        data[keep - fade + i] = int(data[keep - fade + i] * (1.0 - (i + 1) / fade))
    with wave.open(path, "wb") as w:
        w.setparams(params)
        w.writeframes(data.tobytes())
    print(f"{path}: {params.nframes / rate:.2f} s to {keep / rate:.2f} s")


if __name__ == "__main__":
    for path in sys.argv[1:]:
        fit(path)
