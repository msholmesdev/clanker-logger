"""Grows `assets/homestead.map` to the wider map (D40), around the homestead.

    python scripts/make_map.py

Keeps the file's header (its kinds, ground, scatter and legend) and the top-left
100x70 cells, the homestead as it was drawn by hand, exactly as they are, and
lays out every other cell from the plan below: the woods round the homestead,
the near woods, the hills with their loop road and landings, the river with the
trestle that carries the line over it, and the woods over the river, which M12
redoes. It writes the same bytes every time it runs, and running it again on its
own output changes nothing, so the corner can be edited by hand and the rest
laid out again. Edits outside the corner are lost when it runs.

Python's standard library alone. Run by hand; no part of the build.
"""

import math
import pathlib
import sys

MAP = pathlib.Path(__file__).resolve().parent.parent / "assets" / "homestead.map"

# The whole map, and the corner kept from the file: the homestead.
WIDTH, HEIGHT = 300, 220
CORE_W, CORE_H = 100, 70

# The rail line: its columns, ballast, two rails and ballast, the map's height.
RAIL = {76: ":", 77: ":", 78: "|", 79: "|", 80: ":", 81: ":"}

# Keys of the legend.
GRASS, DIRT, WATER, TRESTLE = ".", ",", "~", "%"
PINE, OAK, OLD_OAK, MAPLE, CEDAR = "t", "o", "O", "m", "c"
TREES = PINE + OAK + OLD_OAK + MAPLE + CEDAR

# What the header must hold for the cells this lays out: each is added after the
# line it follows, if it is not there yet.
HEADER = [
    (
        "kind sapling solid",
        "# The deck that carries the line over the river (D40): solid, as water is,\n"
        "# so no one walks it, and the train, which reads no cells, runs over it.\n"
        "kind trestle solid",
    ),
    ("ground water rs noise 12 edge 2 8", "ground trestle hij streaks 8 1 0 edge 0 1"),
    (
        "scatter rail rail_right 100 left:rail",
        "scatter trestle rail_left 100 right:trestle\nscatter trestle rail_right 100 left:trestle",
    ),
    (
        "legend t = trunk + pine",
        "# Each zone's trees (D40), all pines until their species is built: young oak\n"
        "# in the near woods, old oak in the hills, maple on the far bank and cedar\n"
        "# on the far ridge.\n"
        "legend o = trunk + pine\n"
        "legend O = trunk + pine\n"
        "legend m = trunk + pine\n"
        "legend c = trunk + pine\n"
        "legend % = trestle\n"
        "# The places of the wider map (D40), on its roads, for the game and its\n"
        "# tests to find: the fork east of the near woods, the hill road's three\n"
        "# landings, and where the road south and the old foot trail meet the river,\n"
        "# where the bridge and the ford will be (M12).\n"
        "legend F = dirt + fork\n"
        "legend L = dirt + landing\n"
        "legend B = dirt + bridge\n"
        "legend D = dirt + ford",
    ),
]


def mix(*values):
    """A hash of whole numbers to a float in [0, 1), the same on every machine."""
    h = 0x9E3779B97F4A7C15
    for v in values:
        h ^= (v & 0xFFFFFFFFFFFFFFFF) + 0x9E3779B97F4A7C15 + ((h << 6) & 0xFFFFFFFFFFFFFFFF) + (h >> 2)
        h &= 0xFFFFFFFFFFFFFFFF
        h ^= h >> 33
        h = (h * 0xFF51AFD7ED558CCD) & 0xFFFFFFFFFFFFFFFF
        h ^= h >> 33
    return (h >> 11) / float(1 << 53)


def noise(x, y, size, seed):
    """Smooth value noise in [0, 1), blobs about `size` cells across."""
    fx, fy = x / size, y / size
    x0, y0 = math.floor(fx), math.floor(fy)
    tx, ty = fx - x0, fy - y0
    sx, sy = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
    a, b = mix(x0, y0, seed), mix(x0 + 1, y0, seed)
    c, d = mix(x0, y0 + 1, seed), mix(x0 + 1, y0 + 1, seed)
    return (a + (b - a) * sx) + ((c + (d - c) * sx) - (a + (b - a) * sx)) * sy


def river(col):
    """The river's middle row and half its width at `col`: about rows 118 to 126."""
    middle = 122 + 2.5 * math.sin(col / 23.0) + 1.2 * math.sin(col / 9.0 + 1.0)
    half = 3.4 + 0.6 * math.sin(col / 17.0 + 2.0)
    return middle, half


def line(a, b):
    """The cells from a to b, each sharing a side with the last (4-connected)."""
    (x0, y0), (x1, y1) = a, b
    cells = [(x0, y0)]
    x, y = x0, y0
    steps = max(abs(x1 - x0), abs(y1 - y0)) * 4 or 1
    for i in range(1, steps + 1):
        tx = round(x0 + (x1 - x0) * i / steps)
        ty = round(y0 + (y1 - y0) * i / steps)
        while (x, y) != (tx, ty):
            if x != tx and (y == ty or abs(tx - x) >= abs(ty - y)):
                x += 1 if tx > x else -1
            else:
                y += 1 if ty > y else -1
            cells.append((x, y))
    return cells


def path(points):
    cells = []
    for a, b in zip(points, points[1:]):
        cells += line(a, b)
    return cells


# The road east from the homestead to the fork, its top-left cell of a 2x2 brush
# at each point, so it is two cells wide, as the homestead's is.
ROAD_EAST = [(98, 48), (128, 48), (150, 52), (166, 51), (180, 50)]
# The hill road, a loop from the fork round the hills and back (D40).
HILL_LOOP = [
    (180, 50), (200, 50), (206, 32), (220, 18), (248, 12), (272, 20), (284, 48),
    (278, 78), (252, 96), (224, 94), (206, 76), (200, 50),
]
# Its three landings, clearings to park, load and turn in: middle, size.
LANDINGS = [((221, 17), (12, 8)), ((284, 48), (10, 12)), ((250, 96), (14, 8))]
# The road south from the fork to where the bridge will be (M12).
ROAD_SOUTH = [(181, 51), (186, 70), (183, 90), (182, 104), (182, 124)]
# The old foot trail from the road east of the crossing to where the ford will
# be (M12), a cell wide: too narrow for the truck where the trees close in.
TRAIL = [(101, 50), (110, 60), (122, 74), (134, 92), (146, 106), (151, 126)]


def lay_out(core):
    grid = [[GRASS] * WIDTH for _ in range(HEIGHT)]
    open_ = [[False] * WIDTH for _ in range(HEIGHT)]  # cells kept clear of trunks

    def put(col, row, key, clear=1):
        if 0 <= col < WIDTH and 0 <= row < HEIGHT and not (col < CORE_W and row < CORE_H):
            grid[row][col] = key
            for dr in range(-clear, clear + 1):
                for dc in range(-clear, clear + 1):
                    if 0 <= col + dc < WIDTH and 0 <= row + dr < HEIGHT:
                        open_[row + dr][col + dc] = True

    for col, row in path(ROAD_EAST) + path(HILL_LOOP) + path(ROAD_SOUTH):
        for dr in (0, 1):
            for dc in (0, 1):
                put(col + dc, row + dr, DIRT)
    for (mc, mr), (w, h) in LANDINGS:
        for row in range(mr - h // 2, mr + h - h // 2):
            for col in range(mc - w // 2, mc + w - w // 2):
                # Rounded: the corners stay grass.
                dx = (col - mc + 0.5) / (w / 2)
                dy = (row - mr + 0.5) / (h / 2)
                if dx * dx + dy * dy <= 1.15:
                    put(col, row, DIRT)
    for col, row in path(TRAIL):
        put(col, row, DIRT, clear=0)

    for col in range(WIDTH):
        middle, half = river(col)
        for row in range(HEIGHT):
            if abs(row + 0.5 - middle) <= half:
                key = TRESTLE if col in (78, 79) else WATER
                put(col, row, key)
            elif col in RAIL:
                put(col, row, RAIL[col], clear=0)

    # The trees, one at most in each 2x2 cell of the tree grid (D31), on one of
    # its four cells by a hash, as the homestead's were drawn.
    for gr in range(0, HEIGHT, 2):
        for gc in range(0, WIDTH, 2):
            pick = int(mix(gc, gr, 7) * 4)
            col, row = gc + pick % 2, gr + pick // 2
            if col < CORE_W and row < CORE_H:
                continue
            if row >= HEIGHT or col >= WIDTH or grid[row][col] != GRASS or open_[row][col]:
                continue
            key, chance = zone(col, row)
            if mix(gc, gr, 11) < chance:
                grid[row][col] = key

    # The places: the fork, the landings' middles, and the last cell of the road
    # south and of the trail before the water.
    grid[ROAD_EAST[-1][1]][ROAD_EAST[-1][0]] = "F"
    for (col, row), _ in LANDINGS:
        grid[row][col] = "L"
    for points, key in ((ROAD_SOUTH, "B"), (TRAIL, "D")):
        cells = path(points)
        wet = next(i for i, (col, row) in enumerate(cells) if grid[row][col] in (WATER, TRESTLE))
        col, row = cells[wet - 1]
        assert grid[row][col] == DIRT, (key, col, row)
        grid[row][col] = key

    for row in range(CORE_H):
        grid[row][:CORE_W] = list(core[row])
    return ["".join(row) for row in grid]


def zone(col, row):
    """The tree of the zone a cell is in, and the share of tree cells that hold one."""
    middle, _ = river(col)
    edge = (noise(col, row, 9, 3) - 0.5) * 10  # the zones' borders wander
    if row < middle:
        if col + edge < 100:
            # The homestead's pine, with meadows here and there.
            return PINE, 0.0 if noise(col, row, 14, 5) < 0.28 else 0.55
        if col + edge < 180:
            return OAK, 0.72  # young and dense: the cow's ground
        # Old oak in open stands, wide lanes between (D40).
        return OLD_OAK, 0.78 if noise(col, row, 11, 9) > 0.55 else 0.0
    if col + edge < 130:
        return CEDAR, 0.58
    return MAPLE, 0.5


def header(lines):
    text = "\n".join(lines)
    for after, add in HEADER:
        wanted = [line for line in add.splitlines() if not line.startswith("#")]
        present = [line for line in wanted if line in lines]
        if present == wanted:
            continue
        if present:
            sys.exit(f"homestead.map has {present} of a block it lacks the rest of; fix its header by hand")
        if after not in text:
            sys.exit(f"homestead.map has no line {after!r} to add {add.splitlines()[-1]!r} after")
        text = text.replace(after, after + "\n" + add, 1)
    return text.split("\n")


def main():
    lines = MAP.read_text(encoding="utf-8").replace("\r\n", "\n").rstrip("\n").split("\n")
    last = max(i for i, l in enumerate(lines) if l.startswith("legend "))
    head, rows = lines[: last + 1], lines[last + 1 :]
    if len(rows) not in (CORE_H, HEIGHT) or len({len(r) for r in rows}) != 1:
        sys.exit(f"homestead.map's rows are {len(rows)} of {sorted({len(r) for r in rows})} cells")
    core = [row[:CORE_W] for row in rows[:CORE_H]]
    out = header(head) + lay_out(core)
    MAP.write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
    grid = out[len(out) - HEIGHT :]
    count = {key: sum(r.count(key) for r in grid) for key in TREES}
    print(f"{WIDTH}x{HEIGHT} cells, trees {sum(count.values())}: " + ", ".join(f"{k} {n}" for k, n in count.items()))
    for key, name in (("F", "fork"), ("L", "landing"), ("B", "bridge"), ("D", "ford")):
        print(name, [(c, r) for r, row in enumerate(grid) for c, ch in enumerate(row) if ch == key])


if __name__ == "__main__":
    main()
