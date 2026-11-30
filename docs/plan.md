# Logger: plan

The milestones, each with what it adds and the check that ends it. What the game is lives in [design.md](design.md), and why in [decisions.md](decisions.md).

A session reads `AGENTS.md` and this status before any code, and updates the status before it ends.

## Status

- **In hand:** nothing. M3 is done and waits for the designer to try it in `cargo play` (`start = "by_trunk"` in `tuning.toml` begins beside an 11 m trunk; `a` opens cut mode).
- **Done:** M3, bucking (D16, D22, settled with the designer 2026-11-29). With no tree in reach, a fresh press of `a` standing on or facing a trunk opens cut mode; the logger stands still in it. The mark opens at the half meter nearest their feet, slides a half meter a tap along the trunk (the arrows along it; held, after 15 steps, every 4), over cuts already made, never within a half meter of an end or 2 m of the crown's tip. `a`, once let go since opening, swings at the mark; 3 bites cut the piece in two, and moving the mark starts the count again. After a cut the mark rests on it, red, and `a` does nothing there. `b` leaves, even mid-swing. Shown: the mark, a tick each meter from the cut or end before it, and the lengths either side as text on ink. A piece is a `Trunk`, a span of its tree's line (`offset`, `half_meters`, `crown`): the butt side keeps the id, the tip side is new. Events `cut_struck`, `bucked`. Starts `by_trunk`, `cutting`. 58 tests (15 of them bucking, among them plan's check: 11 m cut at 3, 6 and 9 m gives 3, 3, 3 and 2, and mashed input never loses a half meter); `cargo sim check` from both new starts is clean, and so is `cargo sim fuzz`, 60 runs of 900 frames from each of `cutting`, `by_trunk`, `clearing` and `ready_to_fell`.
- **For the designer to judge in M3:** the cut between two pieces shows only as their two light cut ends side by side, which reads faintly; a pixel's gap may read better. The lengths' text is 8 px a glyph, big against a 6 px trunk, and can fall off the top of the screen near the view's edge. Standing on the trunk, the logger hides the mark's foot. Order lengths join the ticks in M5.
- **Done before:** M2, felling. Facing a tree in reach (3 px in front of the feet), `a` swings the axe (24 steps, biting on step 14; held, it keeps swinging), and 6 chops fell a pine the way the logger faces. The ghost, the trunk's box lit on the ground and outlined over the figures, shows whenever a tree is in reach; it is red when the way is blocked by the map's edge, a solid cell, the rail line, another trunk or the logger, and then the last chop is refused (a `fell_refused` event on a fresh press) while the ones before land. The tree becomes a stump in its cell, never solid, and a trunk lying from the stump's edge, 4 px a meter, a cell wide, drawn from butt, bark slices and a crown tip. Events `chopped`, `fell_refused`, `tree_felled`. Starts `ready_to_fell`, `fell_blocked`, `tree_felled`. 42 tests (9 of them felling); `cargo sim check` from the felling starts is clean, and so is `cargo sim fuzz`: 150 runs of 900 frames from `clearing` and 60 from each of `ready_to_fell` and `fell_blocked`.
- **Done before that:** M1, the clearing. The homestead map (100×70 cells: the warehouse and yard, the pond, the track north and the track east over the rail crossing, 934 pines), the logger walking in eight directions with four facings, collision with the warehouse, water and trunks, the camera, y-sorted drawing, and the logger's cap drawn over a tree that hides them. 29 tests; `cargo sim check` and 400 fuzz runs from all three starts are clean.
- **Next:** M4, carrying and delivery. It leans on the weight limit, walking slower when loaded, and the warehouse's stock and capacity, all *Proposed*: confirm them with the designer first. A piece is a span of its tree's line (`Trunk::offset`), so picking one up and putting it down elsewhere needs a position of its own.
- **Known wrong:** nothing. Much of the design is still *Proposed*, and M4 to M6 lean on some of it: the weight limit, stock and capacity, the orders board, and the cow at the ford (D12). Confirm the ones a milestone uses with the designer before building it.
- **After M2, at the designer's ask (2026-11-29):** trees, stumps and the warehouse cast shadows, down and right, in the same darker run as the logger's and the trunks' (D20). Diagonal walking no longer jitters: it moves a pixel a step on both axes (D21), where it moved two pixels in three steps and the world hitched under the camera. 43 tests.
- **For the designer to judge in M2:** in the thick woods most ways are blocked (a 4 to 6 cell line rarely misses every trunk), so trees fall mostly from the edges in; felling down, the tree hides the logger and only their cap shows; the axe and the crown tip of a trunk are small and may want more art; nothing makes a sound yet (Open question 7).
- **Settled with the designer before M2 (2026-11-29):** the felling preview and its blockers (D17), the stump rule (D8), chopping (D18) and 4 px a meter (D19).
- **After the designer's first try of M1:** walking no longer shakes. Speeds are set for an even beat under the camera: 60 px/s along an axis (one pixel a step); the diagonal's 40 px/s an axis then still hitched, and is 60 since D21. The cap shows only when a tree covers the head's middle row from side to side. The logger casts a shadow drawn with `Blend::Darker` (A100), so the engine is pinned at `0c72b43`, and the yard's dirt is a shade lighter so a shadow can darken it.
- **Not yet decided by the designer, chosen for M1:** the map's size and layout, which is map data. Walking diagonally is decided (D21).

## Technical shape

How the design maps onto Clanker Engine, as of engine rev `387b3fe`. Check the guide and source before relying on any of it.

- **Terrain is a map asset, and the map in the state changes as the world does.** Kinds such as grass, dirt, road, rail, ford, water (solid), broken bridge (solid), bridge and buildings (solid). `map.set(cell, kind)` (the engine's A101) changes a cell while the game runs, and collision, tiles, ground and snapshots follow it. A kind the game sets needs a `legend` line in the map even if no row uses it at the start. The bridge repair (M12) sets the bridge's cells from `broken_bridge` to `bridge`, and a bought road (M11) sets its cells to `road`.
- **Trees live in the state, on a hidden grid**, one tree a cell, the cell 2×2 map cells (`trees::TREE_CELL`, a constant, since the map is laid out on it). The trunk stands on one of its tree cell's four map cells, which spreads the woods off a visible grid, and the sprite is nudged a pixel, flipped, stretched and given one of two frames by a hash of the trunk's cell, as is its trunk's length. Each tree has an id from `Ids`, a species, its look and its chops; later milestones add a growth stage. Stumps (`world.stumps`, keeping the tree's id) and felled trunks (`world.trunks`, each with its own id) live in the state too, as will saplings. A piece bucked from a trunk is a `Trunk` too, a span of its tree's line from the stump (`offset`, `half_meters`, and `crown` on the last), so the pieces of one tree lie end to end. A tree is an entity, not a map cell, because of its data and its jittered sprite.
- **The map places the starting trees**: `legend t = trunk + pine`, so a `t` in the rows is both the solid trunk cell and the spawn `trees::from_map` makes the tree from. The rows were laid out by a one-off script and are hand-edited from now on.
- **Ground kinds are ranked so look-alikes meet.** Where two ground kinds meet, any kind ranked between them can show along the edge (the engine's rule 24). The order in `homestead.map` is grass, dirt, building (dirt-looking, under the warehouse), ballast, rail, water. Ballast picks up a dirt shoulder and the pond a muddy, pebbly bank. A new ground kind goes where its fringe looks right; check `--shot` along each edge it touches.
- **Drawing order**: the ground, then shadows in one `Blend::Darker` run (the warehouse's, the trees' and stumps', the trunks', the logger's), the trunks lying flat and the ghost's light, then every standing sprite by the y of its foot (trees' roots, stumps, the warehouse's base, the logger's feet, the axe before or after them by facing), then the ghost's outline. A tree drawn after the logger whose canopy covers the middle of their head hides them, so their cap (`logger_cap`) is drawn over it.
- **Movement** is a `Body` moved with `map.move_body`. Standing trees are solid through the map: a `trunk` kind, solid, whose tile draws as the grass under it, is set on the map cell under each standing tree's trunk when the tree appears (the start, or a sapling's last stage), and set back to the kind it replaced when the tree is felled. So `move_body` stops the player flush at trees and the game needs no collision check of its own. Never set `trunk` on a cell the player or the cow overlaps; check `map.cell_rect(cell).overlaps(body.rect())` first and wait. Stumps, trunks lying down and pieces are never solid (D8).
- **No `physics` crate** (D2). Towed things follow a trail of their puller's past positions and do not collide.
- **Night** is a lights layer with the ambient set by the time of day, a lantern on the player, and headlights as `.cone()` lights.
- **Input** is buttons only: no `POINTER`, no `KEYS`.
- **Canvas** 320×180 and 8 px map cells, so a screen shows 40 × 22 cells.
- **Modules**, as the game grows, one a system, each with its own test file: `player`, `trees` (grid, growth), `felling`, `wood` (trunks and pieces), `bucking`, `haul` (carrying, the cow, vehicles), `warehouse` (stock, orders, shop), `clock` (day and night, sleep), `rail`, `hud`. List each in `AGENTS.md` when it is added.
- **Scenario starts**, set by a `start` field in the tuning: `clearing`, `tree_felled`, `at_warehouse`, `cow_owned` and so on, so a test starts at the moment it checks.

## The first playable: M1 to M7

About the first half hour: walk, chop, buck, haul by hand, fill an order, buy the cow. If this does not feel good, nothing after it will help, so it is played and judged before M8 starts.

### M1. The clearing — done

Adds: the homestead map (warehouse, the clearing, the edge of the near woods, the rail line crossing). The player walks in four directions with collision against solid terrain and standing trees. The camera follows. Pine trees on the hidden grid with their jittered sprites.

Ends when: a test walks the player into a tree and a building and they stop flush; a test checks no two trees share a cell; `cargo sim run --shot end` shows the clearing.

### M2. Felling — done

Adds: chopping with the axe while facing a tree. The ghost of where the trunk will land, red when that direction is blocked. On the last chop the tree becomes a trunk lying on the grid and a stump with no collision. A `tree_felled` event.

Ends when: tests show that N chops fell a tree in the direction faced, that a blocked direction is refused, and that the player walks over the stump but not a standing tree.

### M3. Bucking — done

Adds: cut mode on a trunk, with the cut mark sliding in 0.5 m steps, cuts and the pieces they make, each with a species and a length.

Ends when: a test cuts an 11 m trunk at 3, 6 and 9 m and gets three 3 m pieces and a 2 m one, and lengths always add up to the trunk's.

### M4. Carrying and delivery

Adds: picking up and putting down pieces, a weight limit, walking slower when loaded, the warehouse drop zone, and stock up to its capacity.

Ends when: tests show a delivered piece moves into stock, an overweight pick-up is refused, a full warehouse refuses more, and the loaded walk is slower.

### M5. The warehouse menu

Adds: the orders board (species, length, count, pay; filled from stock), selling leftovers as scrap, money, and the shop with the cow as its first item.

Ends when: tests show filling an order pays and takes the stock, a purchase without the money is refused, and the menu works with buttons alone.

### M6. The cow

Adds: the cow and its sled. It drags a whole log along the trail you walk, slower than walking, and it can take the ford.

Ends when: a test delivers a full log with the cow from a `cow_owned` start, and the sled never overlaps a standing tree or blocks the player.

### M7. The passing train

Adds: a train that crosses the rail line on a schedule, to look at only. It is the goal shown from the start (D7).

Ends when: a test shows the train crosses on schedule, and a sheet of shots shows it crossing the clearing. What a train does to a player standing on the track is decided before this starts (design.md, Open question 8).

**After M7: play it.** Judge the first half hour, then settle the Proposed parts M8 onward use.

## After the first playable

The order follows the progression in design.md. Each milestone gets its "ends when" check written before it starts.

- **M8. Day and night, and sleep.** Light through the day, the lantern, sleep with its bookkeeping, saving. (D10)
- **M9. Planting.** Saplings, the planting ghost, growth each morning. (D9)
- **M10. Cutting upgrades.** Bow saw and chainsaw. (D14)
- **M11. The truck and roads.** Driving, loading (Open question 1), roads and the hills.
- **M12. The river.** The ford's far bank, the bridge repair, maple.
- **M13. The tractor.** Driven felling. (D3)
- **M14. Cabins and headlights.** (D11)
- **M15. The rail station.** Buying it, the train's schedule, loading a flatcar, delivery to stock. (D7)
- **M16. The goal and the ending.** (Open question 2)
