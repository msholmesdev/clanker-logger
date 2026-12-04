"""Writes the wind's lean frames of the pine and the maple (D71) into
assets/world.sprites: Python's standard library alone, run by hand from the
game's folder, `python scripts/make_sway.py`, and no part of the build.

Each sprite's first 8 frames are drawn by hand: four shapes, then the four in
the light tone (D51). This keeps them as they are and writes 16 more after
them: frames 8 to 15 are those 8 with the top of the crown a pixel to the left,
and frames 16 to 23 a pixel to the right, so a tree flipped by its look still
leans the way the wind blows. The rows that move are the top ones, down to the
first that would leave the frame either way or `MOST` rows, so the tip sways
and the trunk stays put. Run again, it writes the same bytes.
"""

import pathlib

SPRITES = pathlib.Path(__file__).resolve().parent.parent / "assets" / "world.sprites"
HAND = 8
MOST = {"pine": 10, "maple": 6}


def lean(frame, most, way):
    rows = list(frame)
    for i, row in enumerate(rows[:most]):
        if row[0] != "." or row[-1] != ".":
            break
        rows[i] = row[1:] + "." if way < 0 else "." + row[:-1]
    return rows


def is_row(line):
    return bool(line) and " " not in line and not line.startswith("#")


def rewrite(lines, name):
    start = lines.index(f"sprite {name}")
    at = start + 1
    while not is_row(lines[at]) or lines[at].split()[0] in ("origin", "shade", "outline"):
        at += 1
    frames, end = [[]], at
    while end < len(lines):
        line = lines[end]
        if is_row(line):
            frames[-1].append(line)
        elif not line and end + 1 < len(lines) and is_row(lines[end + 1]):
            frames.append([])
        else:
            break
        end += 1
    hand = frames[:HAND]
    out = hand + [lean(f, MOST[name], -1) for f in hand] + [lean(f, MOST[name], 1) for f in hand]
    body = []
    for i, frame in enumerate(out):
        if i:
            body.append("")
        body.extend(frame)
    return lines[:at] + body + lines[end:]


def main():
    lines = SPRITES.read_text().split("\n")
    for name in MOST:
        lines = rewrite(lines, name)
    SPRITES.write_text("\n".join(lines), newline="\n")


if __name__ == "__main__":
    main()
