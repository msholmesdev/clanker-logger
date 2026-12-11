#!/usr/bin/env python3
"""Writes assets/shed.sprites: the saw shed (D87), its site, and the cradle's
skids. Run from the repository's root: python3 scripts/make_shed.py"""

W, H = 32, 40


def grid(w, h):
    return [["." for _ in range(w)] for _ in range(h)]


def fill(g, x0, y0, x1, y1, c):
    for y in range(y0, y1):
        for x in range(x0, x1):
            g[y][x] = c


def shed():
    g = grid(W, H)
    # Plank walls, a darker seam every fourth column.
    for y in range(12, H - 1):
        for x in range(1, W - 1):
            g[y][x] = "i" if x % 4 == 1 else "j"
    # The roof: corrugated steel, ridged every other column, over the walls.
    for y in range(2, 12):
        for x in range(0, W):
            g[y][x] = "q" if x % 2 == 0 else "p"
    fill(g, 0, 11, W, 12, "o")
    for x in range(1, W - 1):
        g[1][x] = "q"
    # The door, open, the head saw's blade shining in the dark (zone below).
    fill(g, 10, 22, 22, H - 1, "h")
    fill(g, 9, 21, 23, 22, "w")
    for y in range(21, H - 1):
        g[y][9] = "w"
        g[y][22] = "w"
    blade = ["..qqqq..", ".qpqqpq.", "qpqkkqpq", "qqkkkkqq", "qqkkkkqq", "qpqkkqpq", ".qpqqpq.", "..qqqq.."]
    for dy, row in enumerate(blade):
        for dx, c in enumerate(row):
            if c != ".":
                g[25 + dy][12 + dx] = c
    # The east end open to the cradle, where a giant comes in.
    fill(g, W - 6, 26, W - 1, H - 1, "h")
    for y in range(26, H - 1):
        g[y][W - 6] = "w"
    # A window on the west wall.
    fill(g, 3, 16, 7, 20, "s")
    for x in range(3, 7):
        g[15][x] = "w"
        g[20][x] = "w"
    g[17][4] = "t"
    # The sill of stone along its foot.
    for x in range(1, W - 1):
        g[H - 1][x] = "o"
    return g


def site():
    g = grid(W, H)
    top = 14
    # Posts at the corners and the middle, a beam across, a brace.
    for x in (1, 15, 29):
        fill(g, x, top, x + 2, H - 1, "j")
        for y in range(top, H - 1):
            g[y][x + 1] = "i"
    fill(g, 1, top, W - 1, top + 2, "j")
    fill(g, 1, top + 1, W - 1, top + 2, "i")
    for i in range(10):
        g[top + 2 + i][3 + i] = "i"
        g[top + 2 + i][28 - i] = "i"
    # A stack of planks waiting.
    for y in range(H - 7, H - 1):
        for x in range(5, 27):
            g[y][x] = "n" if x in (5, 26) else ("j" if y % 2 == 0 else "i")
    for x in range(1, W - 1):
        g[H - 1][x] = "o"
    return g


def skid():
    # A timber laid across the cradle, seen from above, its foot on the ground.
    g = grid(4, 18)
    for y in range(18):
        g[y] = list("hjjh") if y % 6 else list("hiih")
    g[0] = list(".ii.")
    return g


def write(f, name, origin, g):
    f.write(f"sprite {name}\norigin {origin[0]} {origin[1]}\nshade topleft\noutline ramp k\n")
    for row in g:
        f.write("".join(row) + "\n")
    f.write("\n")


with open("assets/shed.sprites", "w") as f:
    f.write("# The saw shed (D87), written by scripts/make_shed.py.\n\n")
    f.write("# The shed, 32 by 40, on its lot of 4 by 4 cells west of the cradle: a\n")
    f.write("# steel roof over plank walls, its door open on the head saw, and its east\n")
    f.write("# end open to the cradle. Its origin is its bottom-left corner.\n")
    write(f, "saw_shed", (0, H), shed())
    f.write("# Its site, the day it is bought: posts, a beam, braces and planks.\n")
    write(f, "saw_shed_site", (0, H), site())
    f.write("# A skid of the cradle, 4 by 18, across it; its origin at its foot.\n")
    write(f, "cradle_skid", (2, 18), skid())
