#!/usr/bin/env python3
"""Writes assets/stage.sprites: the town's stage (D88) on its lot, as a fenced
lot with a sign, as a bare frame, and standing; and the two homes down the
lane (M18b), their lot and frame, and standing, recolored from the red home in
assets/town.sprites. Run from the repository's root:
python3 scripts/make_stage.py"""

W, H = 48, 36
# The footprint's top, 6 cells by 2 at the sprite's foot.
FOOT = H - 16


def grid(w, h):
    return [["." for _ in range(w)] for _ in range(h)]


def fill(g, x0, y0, x1, y1, c):
    for y in range(y0, y1):
        for x in range(x0, x1):
            g[y][x] = c


def post(g, x, y0, y1):
    fill(g, x, y0, x + 2, y1, "j")
    for y in range(y0, y1):
        g[y][x + 1] = "i"


def lot(W=W, H=H, FOOT=FOOT):
    g = grid(W, H)
    # A low fence round the footprint: posts every 8 pixels, a rail between.
    for x in range(0, W - 1, 9):
        post(g, x, FOOT - 2, FOOT + 3)
        post(g, x, H - 6, H)
    post(g, W - 2, FOOT - 2, FOOT + 3)
    post(g, W - 2, H - 6, H)
    for x in range(0, W):
        if g[FOOT][x] == ".":
            g[FOOT][x] = "i"
        if g[H - 4][x] == ".":
            g[H - 4][x] = "i"
    for y in range(FOOT, H - 4):
        for x in (0, W - 1):
            g[y][x] = "i"
    # The sign on its post at the front left: a board, written small.
    post(g, 6, 10, H - 6)
    fill(g, 1, 4, 17, 13, "n")
    for x in range(1, 17):
        g[4][x] = "l"
        g[12][x] = "l"
    for y in range(4, 13):
        g[y][1] = "l"
        g[y][16] = "l"
    for y in (6, 8, 10):
        for x in range(3, 15, 2):
            g[y][x] = "m"
    return g


def frame(W=W, H=H, FOOT=FOOT):
    g = grid(W, H)
    # Four posts up, a beam across their tops.
    for x in (2, W - 4):
        post(g, x, 4, H)
    fill(g, 2, 4, W - 2, 6, "j")
    fill(g, 2, 5, W - 2, 6, "i")
    # The deck's frame: its edges and joists, no boards yet.
    for x in range(2, W - 2):
        g[FOOT + 1][x] = "j"
        g[H - 8][x] = "j"
    for x in range(6, W - 4, 6):
        for y in range(FOOT + 1, H - 7):
            g[y][x] = "i"
    for x in (2, 23, W - 4):
        post(g, x, H - 8, H)
    return g


# A home down the lane: 40 by 40 as the town's, on a lot of 5 cells by 3.
HW, HH = 40, 40
HFOOT = HH - 24


def home_frame():
    g = grid(HW, HH)
    # Four corner posts, a ridge beam, rafters down to the eaves: the walls'
    # frame, no boards yet.
    for x in (1, HW - 3):
        post(g, x, 12, HH)
    for x in (13, HW - 15):
        post(g, x, 18, HH)
    fill(g, 1, 17, HW - 1, 19, "j")
    fill(g, 1, 18, HW - 1, 19, "i")
    fill(g, 6, 3, HW - 6, 5, "j")
    for i in range(0, 14):
        g[4 + i][6 - i // 3 if 6 - i // 3 > 0 else 0] = "i"
        g[4 + i][HW - 7 + i // 3 if HW - 7 + i // 3 < HW else HW - 1] = "i"
    for x in range(8, HW - 8, 6):
        for y in range(5, 17):
            g[y][x] = "i"
    for x in range(1, HW - 1):
        g[HH - 1][x] = "h"
    return g


def red_home():
    """The first frame of the town's `home`, the red one."""
    lines = open("assets/town.sprites").read().split("\n")
    at = lines.index("sprite home")
    rows = [line for line in lines[at + 4 : at + 4 + HH]]
    assert all(len(row) == HW for row in rows), "the town's home is 40 by 40"
    return [list(row) for row in rows]


def recolor(g, swap):
    return [[swap.get(c, c) for c in row] for row in g]


def stage():
    g = frame()
    # The deck laid with boards, seen from above.
    for y in range(FOOT + 1, H - 8):
        for x in range(2, W - 2):
            g[y][x] = "j" if y % 2 else "n"
    # Its front: boards upright, a seam every fourth.
    for y in range(H - 8, H - 1):
        for x in range(2, W - 2):
            g[y][x] = "h" if x % 4 == 0 else "i"
    for x in range(2, W - 2):
        g[H - 1][x] = "h"
        g[H - 8][x] = "j"
    # Steps up at the middle of its front.
    fill(g, 20, H - 4, 28, H - 2, "n")
    fill(g, 20, H - 2, 28, H, "m")
    # Bunting under the beam: red, cream and yellow.
    flags = "vwE"
    for i, x in enumerate(range(5, W - 6, 4)):
        c = flags[i % 3]
        fill(g, x, 6, x + 3, 7, c)
        g[7][x + 1] = c
    # A lantern hung inside each post.
    for x in (5, W - 8):
        fill(g, x, 7, x + 3, 8, "o")
        fill(g, x, 8, x + 3, 11, "E")
        g[8][x] = "o"
        g[8][x + 2] = "o"
        fill(g, x, 11, x + 3, 12, "o")
    return g


def write(f, name, origin, frames):
    f.write(f"sprite {name}\norigin {origin[0]} {origin[1]}\nshade topleft\noutline ramp k\n")
    for index, g in enumerate(frames):
        if index:
            f.write("\n")
        for row in g:
            f.write("".join(row) + "\n")
    f.write("\n")


with open("assets/stage.sprites", "w") as f:
    f.write("# The town's stage (D88), written by scripts/make_stage.py.\n\n")
    f.write("# The stage, 48 by 36, on its lot of 6 by 2 cells between Rosa's home and\n")
    f.write("# the pond; its origin the bottom-left of its footprint. Frame 0, the lot\n")
    f.write("# fenced with its sign; 1, the bare frame the day its last part comes; 2,\n")
    f.write("# standing, its boards laid, bunting under the beam and a lantern inside each\n")
    f.write("# post, lit from dusk to dawn.\n")
    write(f, "stage", (0, H), [lot(), frame(), stage()])
    f.write("\n# A home down the lane (M18b), 40 by 40, on its lot of 5 cells by 3; its\n")
    f.write("# origin the bottom-left of its footprint. Frame 0, the lot fenced with its\n")
    f.write("# sign; 1, the bare frame the day its last logs come.\n")
    write(f, "home_lot", (0, HH), [lot(HW, HH, HFOOT), home_frame()])
    f.write("# The homes down the lane standing: the red home's shape, 0 in fresh pine\n")
    f.write("# boards, the west's, and 1 painted green, the east's.\n")
    red = red_home()
    west = recolor(red, {"u": "m", "v": "n", "x": "n"})
    east = recolor(red, {"u": "f", "v": "g", "x": "g"})
    write(f, "lane_home", (0, HH), [west, east])
