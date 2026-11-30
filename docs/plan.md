# Logger: plan

The milestones, each with what it adds and the check that ends it. What the game is lives in [design.md](design.md), and why in [decisions.md](decisions.md).

A session reads `AGENTS.md` and this status before any code, and updates the status before it ends.

## Status

- **In hand:** nothing. M6 is done and waits for the designer to try it in `cargo play`: `start = "cow_owned"` in `tuning.toml` begins in the yard with the cow bought and standing left of the door (Z at it takes its lead), and `start = "hauling"` begins in the woods with an 11 m trunk on the sled.
- **Done:** M6, the cow (D27, settled with the designer 2026-11-29: you lead it, it is slow only with a log on the sled, the ford waits for M12, and a whole log is bucked in the yard or goes into stock whole). Bought, the cow (`world.cow`) stands on the map's `cow` spawn in the yard. `a` at it, with empty hands, takes its lead; led, it walks the trail of pixels the logger's feet were on, 16 behind them, and the sled 14 behind it on the same trail, colliding with nothing; `b` with empty hands and an empty sled lets go. Leading, holding `a` at a piece over the hand's limit puts it on the sled, a whole trunk too, and the logger then walks at the loaded speeds (30 px/s); a piece they can lift still goes in their arms. `b` puts the sled's log down in front of them where the ghost shows, and `a` in the drop zone puts it into stock as one piece. The cow and its sled block a tree's fall as the logger does. The log on the sled is drawn from the sled toward where the sled was its length ago. Events `lead_taken`, `lead_dropped`, `loaded` (and `put_down`, `delivered`, `stock_full` for the sled's log too). Starts `cow_owned`, `leading`, `hauling`. Module `cow`, sprites `cow.sprites`, tuning `[cow]`. 124 tests (18 of them the cow, one of which fells a tree from `cow_owned`, fetches the cow, loads the whole trunk, walks it home round the trees and delivers it); `cargo sim check` from the three cow starts, and `cargo sim fuzz`, 60 runs of 900 frames from each of them and of `clearing`, `pieces`, `carrying`, `stock_full`, `at_warehouse`, `menu`, `ready_to_fell`, `cutting` and `by_trunk`, are clean.
- **For the designer to judge in M6:** the cow's art is a first pass: a side view, a front and a back, two frames of walk each, and a small sled. The cow walks close at the logger's heels (`[cow] gap`), and the logger walks through it when they turn back. The log on the sled is drawn in plain lines without the bark's variety, at any angle; on a turn among trees it can show across a tree's foot; and put down, it appears in front of the logger, not where the sled was. Leading with an empty sled, the hint bar shows "X let go" the whole time, and with a log on the sled the put-down ghost, up to 11 m long, shows in front of the logger the whole way home. A loaded cow cannot be left standing: `b` unloads first. A whole log in stock takes one of the 12 places and only sells as scrap ($22 for 11 m). The sled has no weight limit, which will matter when heavier species come. Nothing makes a sound yet. `src/bucking.rs` (444 lines) and `src/cow.rs` (about 510, a quarter of it drawing) are over the 400 a module is kept to, and want splitting.
- **Done before:** M5, the warehouse menu (D26, settled with the designer 2026-11-29: scrap, a filled order replaced at once, orders filled whole, and a shop of the cow and a bigger warehouse). In the drop zone with empty hands and no piece at hand, `a` opens the menu and the logger stands still: three tabs, orders, stock and shop, turned with left and right, a row picked with up and down, `a` acting on it once a press, `b` closing. The board (`world.orders`) holds 3 orders, each 2 to 4 pieces of pine of 2 to 4 m by half meters, no two of one length, paying $10 a meter; `a` fills one when the stock holds its count of exactly that length, takes the first such pieces, adds the pay to `world.money`, and a new order drawn from `world.rng` takes its row. The stock's tab lists the stock by kind and `a` sells one piece as scrap, $2 a meter. The shop sells the cow and sled ($500; `world.bought` only, nothing appears until M6) and the bigger warehouse ($150, 12 pieces to 18: `warehouse::capacity`). In cut mode, yellow ticks mark where a cut makes a piece an order asks for. The hint bar offers "Z warehouse" in the zone and names the menu's action or why not. Events `order_filled`, `order_refused`, `scrap_sold`, `bought`, `purchase_refused`. Starts `at_warehouse`, `menu`. Modules `orders`, `shop`, `menu`. 106 tests (10 of them orders, 4 the shop, 10 the menu); `cargo sim check` from `at_warehouse` and `menu`, and `cargo sim fuzz`, 60 runs of 900 frames from each of `at_warehouse`, `menu`, `clearing`, `pieces`, `carrying`, `stock_full`, `cutting`, `by_trunk` and `ready_to_fell`, are clean.
- **For the designer to judge in M5:** every number is a first guess: 3 orders, 2 to 4 pieces of 2 to 4 m, $10 a meter and $2 as scrap, the cow at $500 (about 5 trees' worth) and the bigger warehouse at $150. The money shows only in the menu. The panel covers the middle of the screen, the logger and the warehouse with it. A piece lying in the drop zone keeps `a` for cutting and lifting while the logger stands at it, so the menu opens from another spot in the zone. The cow can be bought and then nothing happens until M6. A piece with the crown's tip counts for an order as any other. The order ticks in cut mode are small, and orders a half meter apart put them side by side. A third stack of the woodpile, past 12 pieces, reaches further right over the yard.
- **Earlier:** M4, carrying and delivery (D23, D24, settled with the designer 2026-11-29). At a piece with empty hands and no tree in reach, `a` is a press: let go within 18 steps (0.3 s) it opens cut mode, held 18 it lifts the piece at hand, or is refused out loud if it weighs over the limit, and the logger stands still while it is down. A piece weighs its length times its species' weight a meter: pine 20 kg/m, a limit of 80 kg (4 m of pine), heavy over 40 kg (over 2 m), when the walk is 30 px/s on each axis, a pixel every other step. Carrying, `a` in the drop zone (4 by 2 cells below the door, outlined in yellow) delivers into stock, which holds 12 pieces and refuses more; `b` puts the piece down from the cell under the feet the way they face, where a ghost shows it, refused where a fall would be; the logger neither chops nor cuts. Stock shows as a woodpile right of the warehouse. A trunk's `stump` is now `base`, and a line is keyed by tree, base and way (`wood::Line`), so a piece put down lies on a line of its own. Events `lifted`, `lift_refused`, `put_down`, `put_down_refused`, `delivered`, `stock_full`. Starts `pieces`, `carrying`, `stock_full`. 71 tests then.
- **After M4, at the designer's ask (2026-11-29):** a hint bar along the bottom names what the keys do right now, by keyboard key (D25): "Z chop", "Z cut  hold Z lift", "Z cut here  <> move mark  X done", "Z deliver 3/12  X put down", and why when nothing can be done. An action that would be refused is not offered. `[hud] hints` turns it off. To judge: the band covers the bottom 11 px of the world while it shows.
- **Fixed after M4, at the designer's report (2026-11-29):** carrying a heavy piece diagonally up and right or down and left stuttered: the map rounds half pixels up, so the two axes stepped on alternate frames. The walk keeps its own beat in sixtieths of a pixel (`Player::beat`) and moves the map in whole pixels, the same on both axes (D21). A test walks loaded all eight ways, from standing and after a turn.
- **For the designer to judge in M4:** the logger has no carrying pose: the piece is drawn across their arms at the waist, in front of them, or behind them facing up, where little of it shows. The woodpile stacks short pieces 4 px apart and reads more like a rack than a pile. The put-down ghost shows the whole time a piece is carried. The pile and the zone are flat on the ground, so the logger walks over the pile.
- **And before that:** M3, bucking (D16, D22). Cut mode on a trunk lying down, a mark sliding in half meters over cuts, three swings to cut; pieces as spans of their tree's line. 58 tests then.
- **For the designer to judge in M3:** the cut between two pieces shows only as their two light cut ends side by side, which reads faintly; the lengths' text is big against a 6 px trunk and can fall off the top of the screen; standing on the trunk, the logger hides the mark's foot.
- **Before that:** M2, felling. Facing a tree in reach (3 px in front of the feet), `a` swings the axe (24 steps, biting on step 14; held, it keeps swinging), and 6 chops fell a pine the way the logger faces. The ghost, the trunk's box lit on the ground and outlined over the figures, shows whenever a tree is in reach; it is red when the way is blocked by the map's edge, a solid cell, the rail line, another trunk or the logger, and then the last chop is refused (a `fell_refused` event on a fresh press) while the ones before land. The tree becomes a stump in its cell, never solid, and a trunk lying from the stump's edge, 4 px a meter, a cell wide, drawn from butt, bark slices and a crown tip. Events `chopped`, `fell_refused`, `tree_felled`. Starts `ready_to_fell`, `fell_blocked`, `tree_felled`. 42 tests (9 of them felling); `cargo sim check` from the felling starts is clean, and so is `cargo sim fuzz`: 150 runs of 900 frames from `clearing` and 60 from each of `ready_to_fell` and `fell_blocked`.
- **And before:** M1, the clearing. The homestead map (100×70 cells: the warehouse and yard, the pond, the track north and the track east over the rail crossing, 934 pines), the logger walking in eight directions with four facings, collision with the warehouse, water and trunks, the camera, y-sorted drawing, and the logger's cap drawn over a tree that hides them. 29 tests; `cargo sim check` and 400 fuzz runs from all three starts are clean.
- **Next:** M7, the passing train. What a train does to a logger, a cow or a sled standing on the track is Open question 8 and is decided with the designer before M7 starts; the train's schedule and that it is only looked at come from D7, part of which is *Proposed*. After M7 the first playable is played and judged before M8.
- **Known wrong:** nothing. Much of the design is still *Proposed*: the ford and that the cow needs no feeding (D12) wait for M12, and the orders board's refresh each morning for M8. Confirm the ones a milestone uses with the designer before building it.
- **After M2, at the designer's ask (2026-11-29):** trees, stumps and the warehouse cast shadows, down and right, in the same darker run as the logger's and the trunks' (D20). Diagonal walking no longer jitters: it moves a pixel a step on both axes (D21), where it moved two pixels in three steps and the world hitched under the camera. 43 tests.
- **For the designer to judge in M2:** in the thick woods most ways are blocked (a 4 to 6 cell line rarely misses every trunk), so trees fall mostly from the edges in; felling down, the tree hides the logger and only their cap shows; the axe and the crown tip of a trunk are small and may want more art; nothing makes a sound yet (Open question 7).
- **Settled with the designer before M2 (2026-11-29):** the felling preview and its blockers (D17), the stump rule (D8), chopping (D18) and 4 px a meter (D19).
- **After the designer's first try of M1:** walking no longer shakes. Speeds are set for an even beat under the camera: 60 px/s along an axis (one pixel a step); the diagonal's 40 px/s an axis then still hitched, and is 60 since D21. The cap shows only when a tree covers the head's middle row from side to side. The logger casts a shadow drawn with `Blend::Darker` (A100), so the engine is pinned at `0c72b43`, and the yard's dirt is a shade lighter so a shadow can darken it.
- **Not yet decided by the designer, chosen for M1:** the map's size and layout, which is map data. Walking diagonally is decided (D21).

## Technical shape

How the design maps onto Clanker Engine, as of engine rev `387b3fe`. Check the guide and source before relying on any of it.

- **Terrain is a map asset, and the map in the state changes as the world does.** Kinds such as grass, dirt, road, rail, ford, water (solid), broken bridge (solid), bridge and buildings (solid). `map.set(cell, kind)` (the engine's A101) changes a cell while the game runs, and collision, tiles, ground and snapshots follow it. A kind the game sets needs a `legend` line in the map even if no row uses it at the start. The bridge repair (M12) sets the bridge's cells from `broken_bridge` to `bridge`, and a bought road (M11) sets its cells to `road`.
- **Trees live in the state, on a hidden grid**, one tree a cell, the cell 2×2 map cells (`trees::TREE_CELL`, a constant, since the map is laid out on it). The trunk stands on one of its tree cell's four map cells, which spreads the woods off a visible grid, and the sprite is nudged a pixel, flipped, stretched and given one of two frames by a hash of the trunk's cell, as is its trunk's length. Each tree has an id from `Ids`, a species, its look and its chops; later milestones add a growth stage. Stumps (`world.stumps`, keeping the tree's id) and felled trunks (`world.trunks`, each with its own id) live in the state too, as will saplings. A piece bucked from a trunk is a `Trunk` too, a span of a line (`wood::Line`: the tree, the base cell, the way) from `offset`, with `crown` on the last, so the pieces of one tree lie end to end; one put down starts a line of its own from the cell the logger stood in. Off the ground, carried (`world.carry`) or in stock (`world.stock`), a piece is a `Piece`, keeping its id, species, tree and length. A tree is an entity, not a map cell, because of its data and its jittered sprite.
- **The map places the starting trees**: `legend t = trunk + pine`, so a `t` in the rows is both the solid trunk cell and the spawn `trees::from_map` makes the tree from. The rows were laid out by a one-off script and are hand-edited from now on.
- **Ground kinds are ranked so look-alikes meet.** Where two ground kinds meet, any kind ranked between them can show along the edge (the engine's rule 24). The order in `homestead.map` is grass, dirt, building (dirt-looking, under the warehouse), ballast, rail, water. Ballast picks up a dirt shoulder and the pond a muddy, pebbly bank. A new ground kind goes where its fringe looks right; check `--shot` along each edge it touches.
- **Drawing order**: the ground, then shadows in one `Blend::Darker` run (the warehouse's, the trees' and stumps', the trunks', the logger's), the trunks lying flat and the ghost's light, then every standing sprite by the y of its foot (trees' roots, stumps, the warehouse's base, the logger's feet, the axe before or after them by facing), then the ghost's outline. A tree drawn after the logger whose canopy covers the middle of their head hides them, so their cap (`logger_cap`) is drawn over it.
- **Movement** is a `Body` moved with `map.move_body`. Standing trees are solid through the map: a `trunk` kind, solid, whose tile draws as the grass under it, is set on the map cell under each standing tree's trunk when the tree appears (the start, or a sapling's last stage), and set back to the kind it replaced when the tree is felled. So `move_body` stops the player flush at trees and the game needs no collision check of its own. Never set `trunk` on a cell the player or the cow overlaps; check `map.cell_rect(cell).overlaps(body.rect())` first and wait. Stumps, trunks lying down and pieces are never solid (D8).
- **No `physics` crate** (D2). Towed things follow a trail of their puller's past positions and do not collide. The cow is the first (D27): `Cow::trail` holds the pixels the logger's feet were on, a pixel apart, each a place their body stood clear of every solid cell, so the cow at its `place` on the trail and the sled `sled_gap` behind it are never on a tree with no check of their own. `cow::step` runs after the logger's and grows the trail to their feet; feet that are suddenly elsewhere, as a start puts them, stand the cow there and begin the trail again. The log on the sled is drawing only. A trailer would follow a vehicle's trail the same way.
- **Night** is a lights layer with the ambient set by the time of day, a lantern on the player, and headlights as `.cone()` lights.
- **Input** is buttons only: no `POINTER`, no `KEYS`.
- **Canvas** 320×180 and 8 px map cells, so a screen shows 40 × 22 cells.
- **The menu** is state like the rest: `world.menu` is the open tab and row, `world.orders` the board, `world.money` dollars and `world.bought` the shop's items owned. While it is open, `step` gives the input to `menu::step` alone. It is drawn in screen space, tagged `hud` with id 1 (the hint bar is id 0), from `menu::rows`, runs of text at columns, which `menu::lines` gives a test as plain text. New orders are drawn from `world.rng`, the game's only use of it so far, and `orders::top_up` keeps the board at the tuning's `slots` each step.
- **Modules**, as the game grows, one a system, each with its own test file: `player`, `trees` (grid, growth), `felling`, `wood` (trunks and pieces), `bucking`, `haul` (carrying), `cow` (the cow and its sled), vehicles in modules of their own, `warehouse` (stock), `orders`, `shop`, `menu`, `clock` (day and night, sleep), `rail`, `hud` (the hint bar). List each in `AGENTS.md` when it is added.
- **Scenario starts**, set by a `start` field in the tuning: `clearing`, `tree_felled`, `at_warehouse`, `menu`, `cow_owned`, `leading`, `hauling` and so on, so a test starts at the moment it checks.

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

### M4. Carrying and delivery — done

Adds: picking up and putting down pieces, a weight limit, walking slower when loaded, the warehouse drop zone, and stock up to its capacity.

Ends when: tests show a delivered piece moves into stock, an overweight pick-up is refused, a full warehouse refuses more, and the loaded walk is slower.

### M5. The warehouse menu — done

Adds: the orders board (species, length, count, pay; filled from stock), selling leftovers as scrap, money, and the shop with the cow as its first item.

Ends when: tests show filling an order pays and takes the stock, a purchase without the money is refused, and the menu works with buttons alone.

### M6. The cow — done

Adds: the cow and its sled. It drags a whole log along the trail you walk, slower than walking with a log on the sled. The ford is left to M12, where the river is (D27).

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
- **M12. The river.** The river and its ford, which the logger and the cow cross (D12, *Proposed*), the far bank, the bridge repair, maple.
- **M13. The tractor.** Driven felling. (D3)
- **M14. Cabins and headlights.** (D11)
- **M15. The rail station.** Buying it, the train's schedule, loading a flatcar, delivery to stock. (D7)
- **M16. The goal and the ending.** (Open question 2)
