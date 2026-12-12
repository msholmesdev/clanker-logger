#!/usr/bin/env python3
"""Writes assets/stage.sprites: the town's stage (D88) on its lot, as a fenced
lot with a sign, as a bare frame, and standing; and the two homes down the
lane (M18b), their lot and frame, and standing, recolored from the red home in
assets/town.sprites; and the nursery (M18c), its lot, frame, and standing with
its bed of seedlings; and the church (M18d), its lot, frame, and standing
with its bell. Run from the repository's root:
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


# The nursery (M18c): 72 by 48 on its lot of 9 cells by 5, a glasshouse on the
# west six cells and a bed of seedlings in pots on the east three.
NW, NH = 72, 48
NFOOT = NH - 40
# The glasshouse's west and east edges, and its door.
GX0, GX1 = 2, 54
DOOR = (24, 32)


def nursery_frame():
    g = grid(NW, NH)
    # Posts at the corners and the middle, a ridge beam and an eaves beam,
    # rafters between them: the glasshouse's frame, no glass yet.
    for x in (GX0, 26, GX1 - 2):
        post(g, x, 16, NH)
    fill(g, GX0, 2, GX1, 4, "j")
    fill(g, GX0, 3, GX1, 4, "i")
    fill(g, GX0, 16, GX1, 18, "j")
    fill(g, GX0, 17, GX1, 18, "i")
    for x in range(GX0, GX1, 8):
        for y in range(4, 16):
            g[y][x] = "i"
    # The bed's boards, laid out, no soil yet.
    for x in range(56, NW - 1):
        g[NH - 1][x] = "h"
        g[NH - 14][x] = "j"
    for y in range(NH - 14, NH):
        g[y][56] = "j"
        g[y][NW - 2] = "j"
    return g


# Where the pots stand in the bed, the first few first: the bottom of each.
POTS = [(59, 42), (63, 46), (67, 38), (63, 38), (59, 46), (67, 42), (59, 38), (63, 42), (67, 46)]


def nursery(pots):
    g = grid(NW, NH)
    # The roof: glass panes, lighter toward the ridge, between rafters.
    fill(g, GX0, 2, GX1, 17, "t")
    fill(g, GX0, 2, GX1, 7, "q")
    for x in range(GX0, GX1 + 1, 8):
        for y in range(2, 17):
            g[y][min(x, GX1 - 1)] = "i"
    fill(g, GX0, 2, GX1, 3, "h")
    fill(g, GX0, 16, GX1, 18, "j")
    # The front: glass, the green of the plants inside low behind it.
    fill(g, GX0, 18, GX1, 40, "s")
    for x in range(GX0 + 2, GX1 - 2, 5):
        fill(g, x, 32, x + 3, 40, "c")
        fill(g, x + 1, 30, x + 2, 32, "d")
        g[33][x + 1] = "d"
    for x in range(GX0, GX1 + 1, 8):
        for y in range(18, 40):
            g[y][min(x, GX1 - 1)] = "i"
    for x in range(GX0, GX1):
        g[28][x] = "i"
    # A glint on each upper pane.
    for x in range(GX0 + 2, GX1 - 2, 8):
        g[20][x + 3] = "q"
        g[21][x + 2] = "q"
        g[22][x + 1] = "q"
    # The knee wall of boards under the glass.
    for y in range(40, NH):
        for x in range(GX0, GX1):
            g[y][x] = "h" if x % 4 == 0 else "j"
    for x in range(GX0, GX1):
        g[40][x] = "i"
        g[NH - 1][x] = "h"
    # The door: a glazed door in a dark frame, its handle brass.
    fill(g, DOOR[0], 24, DOOR[1], NH, "h")
    fill(g, DOOR[0] + 1, 25, DOOR[1] - 1, 37, "t")
    fill(g, DOOR[0] + 1, 38, DOOR[1] - 1, NH - 1, "i")
    g[30][DOOR[1] - 2] = "E"
    # The bed: a box of boards full of soil.
    fill(g, 56, NH - 14, NW - 1, NH, "j")
    fill(g, 57, NH - 13, NW - 2, NH - 1, "l")
    for x in range(58, NW - 2, 3):
        g[NH - 9][x] = "m"
        g[NH - 4][x + 1] = "m"
    for x in range(56, NW - 1):
        g[NH - 1][x] = "h"
    # The pots, each a seedling over it.
    for x, y in POTS[:pots]:
        fill(g, x - 1, y - 1, x + 2, y + 1, "v")
        g[y - 1][x - 1] = "x"
        g[y][x - 1] = "u"
        g[y][x + 1] = "u"
        g[y - 2][x] = "d"
        g[y - 3][x - 1] = "d"
        g[y - 3][x + 1] = "c"
    return g


# The church (M18d): 72 by 64 on its lot of 9 cells by 4, a timber hall with
# a bell tower over its door.
CW, CH = 72, 64
CFOOT = CH - 32
# The tower's west and east edges, the door's, and where the bell hangs.
TX0, TX1 = 28, 44
CDOOR = (31, 41)
BELL = (36, 7)


def church_frame():
    g = grid(CW, CH)
    # The hall's posts and its eaves and ridge beams, rafters between.
    for x in (2, 18, 52, CW - 4):
        post(g, x, 26, CH)
    fill(g, 2, 26, CW - 2, 28, "j")
    fill(g, 2, 27, CW - 2, 28, "i")
    fill(g, 2, 16, CW - 2, 18, "j")
    for x in range(4, CW - 4, 8):
        for y in range(18, 26):
            g[y][x] = "i"
    # The tower's four posts and its two floors, no boards yet.
    for x in (TX0, TX1 - 2):
        post(g, x, 2, CH)
    for y in (2, 14):
        fill(g, TX0, y, TX1, y + 2, "j")
        fill(g, TX0, y + 1, TX1, y + 2, "i")
    for x in range(2, CW - 2):
        g[CH - 1][x] = "h"
    return g


def church():
    g = grid(CW, CH)
    # The roof: wooden shingles in rows, darker at the eaves.
    fill(g, 2, 14, CW - 2, 28, "i")
    for y in range(15, 28, 3):
        for x in range(2 + (y % 2) * 2, CW - 2, 4):
            g[y][x] = "h"
    fill(g, 2, 26, CW - 2, 28, "h")
    fill(g, 2, 14, CW - 2, 15, "j")
    # The walls: pale boards upright, a seam every fourth.
    for y in range(28, CH):
        for x in range(2, CW - 2):
            g[y][x] = "m" if x % 4 == 0 else "n"
    for x in range(2, CW - 2):
        g[CH - 1][x] = "l"
    # Four tall windows, two each side, arched, a glint in each.
    for x0 in (7, 17, 49, 59):
        fill(g, x0, 36, x0 + 6, 54, "o")
        fill(g, x0 + 1, 34, x0 + 5, 36, "o")
        fill(g, x0 + 1, 37, x0 + 5, 53, "t")
        fill(g, x0 + 2, 35, x0 + 4, 37, "t")
        g[44][x0 + 1:x0 + 5] = ["o"] * 4
        g[39][x0 + 2] = "q"
        g[40][x0 + 1] = "q"
    # The tower over the door: boards, a louvred belfry, the bell in it, and
    # a cap of shingles.
    fill(g, TX0, 2, TX1, CH, "n")
    for y in range(14, CH):
        g[y][TX0] = "j"
        g[y][TX1 - 1] = "j"
    fill(g, TX0, 0, TX1, 3, "h")
    fill(g, TX0 + 2, 0, TX1 - 2, 1, "i")
    fill(g, TX0 + 2, 3, TX1 - 2, 13, "h")
    fill(g, TX0, 13, TX1, 15, "j")
    bx, by = BELL
    fill(g, bx - 2, by - 3, bx + 2, by + 3, "E")
    fill(g, bx - 3, by + 1, bx + 3, by + 3, "E")
    fill(g, bx - 1, by - 4, bx + 1, by - 3, "F")
    g[by + 3][bx] = "F"
    for y in range(by - 2, by + 3):
        g[y][bx - 2] = "F"
    # A round window over the door, and the door: two leaves of dark boards,
    # arched, with iron straps.
    fill(g, bx - 3, 20, bx + 3, 26, "o")
    fill(g, bx - 2, 21, bx + 2, 25, "t")
    fill(g, CDOOR[0], 44, CDOOR[1], CH, "h")
    fill(g, CDOOR[0] + 1, 42, CDOOR[1] - 1, 44, "h")
    fill(g, CDOOR[0] + 1, 45, CDOOR[1] - 1, CH - 1, "i")
    for x in range(CDOOR[0] + 1, CDOOR[1] - 1):
        g[50][x] = "o"
        g[57][x] = "o"
    g[48][bx] = "h"
    for y in range(45, CH - 1):
        g[y][bx] = "h"
    # Steps before the door.
    fill(g, CDOOR[0] - 1, CH - 2, CDOOR[1] + 1, CH, "p")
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
    f.write("\n# The nursery (M18c), 72 by 48, on its lot of 9 cells by 5 east of the lane\n")
    f.write("# by the pond; its origin the bottom-left of its footprint. Frame 0, the lot\n")
    f.write("# fenced with its sign; 1, the bare frame of the glasshouse and the bed's\n")
    f.write("# boards the day its last part comes; standing, 2 with a few pots of\n")
    f.write("# seedlings in its bed, 3 with more, 4 with the bed full.\n")
    write(f, "nursery", (0, NH), [lot(NW, NH, NFOOT + 8), nursery_frame(), nursery(3), nursery(6), nursery(9)])
    f.write("\n# The church (M18d), 72 by 64, on its lot of 9 cells by 4 at the lane's end;\n")
    f.write("# its origin the bottom-left of its footprint. Frame 0, the lot fenced with\n")
    f.write("# its sign; 1, the bare frame of the hall and its tower the day its last part\n")
    f.write("# comes; 2, standing, its bell in the tower over the door.\n")
    write(f, "church", (0, CH), [lot(CW, CH, CFOOT), church_frame(), church()])
