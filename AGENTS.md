# Logger

A game on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. It is a cozy top-down logging game (`docs/design.md`). So far (M1 to M7) the logger walks a clearing of pine woods round their warehouse, with a pond and a rail line, and the camera follows; facing a tree, they chop it down with the axe, the way they face, onto the cells a ghost shows, leaving a stump and a trunk lying on the ground; at the trunk, they buck it into pieces at a mark they slide along it in half meters; and they carry the pieces one at a time, slower when heavy, to the drop zone at the warehouse's door, into its stock; and there, with empty hands, they open the warehouse's menu, where orders take pieces from stock for money, the rest sells as scrap, and a shop sells the cow and a bigger warehouse. The cow, its lead taken, follows the logger's trail with a sled behind it that takes a log too heavy to lift, a whole trunk too, which they bring home at the loaded pace. A train of logs passes on the rail line every 3 minutes; the crossing's signals flash and the track is closed before it comes, it stops short of anyone on the rails and waits, and its smoke drifts west over the woods into view from the yard.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine` and `serde`.

## The project

- The canvas is 320×180. The window scales it ×4, and screenshots ×2 unless `--scale` says otherwise.
- The origin is top-left, +x is right, +y is down. Units are pixels and seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is the game, a `World` that implements the engine's `Game`, whose `NAME` is `logger` and `TITLE` `Logger`: its `Tuning`, `Event`, state, and the draw that sorts the world's sprites by the y of their feet. Shadows are drawn first, right after the ground, with `Blend::Darker`. Each system is a module:
  - `src/player.rs`: the logger's body, walking, facing, frames, the swing under way and the axe drawn with it, and the cap drawn over a tree that hides them, their shadow; speeds set so each step moves whole pixels on an even beat.
  - `src/trees.rs`: standing trees on the hidden tree grid of 2×2 map cells, one each; the solid `trunk` cell under each; their looks and trunk lengths from a hash of the cell; their chops and shake; stumps; the shadows of both.
  - `src/felling.rs`: the tree in reach, the swing of the axe and its chops, the preview of the fall with what blocks it, the fall itself, and the ghost.
  - `src/wood.rs`: felled trunks and the pieces bucked from them, lying on the grid, 4 px a meter: each a span of a `Line` (its tree, its base cell, its way) from `offset`, its cells, `draw_log` (cut ends, bark, the crown's tip on the last) and their check; and `Piece`, a piece off the ground, carried or in stock.
  - `src/bucking.rs`: cut mode (D22): opening it at a trunk, the mark and its slide over cuts, the swings and bites at it, `buck`, which cuts a trunk in two, and the mark, the meter ticks, the yellow ticks at the lengths orders ask for, and the lengths drawn over the figures.
  - `src/haul.rs`: carrying by hand (D23): weights, the press of `a` at a piece (a tap opens cut mode, a hold lifts), the lift and its limit, the heavy walk, putting down and its ghost, and the load drawn in the logger's arms. A piece over the limit goes onto the sled of a cow being led, and `put_piece` is the piece `b` puts down: the one carried, or else the sled's log.
  - `src/cow.rs`: the cow and its sled (D27): `Cow`, its trail of the logger's past feet and its place on it, arriving in the yard when bought, taking the lead and letting go, `offer`, what `a` does with it, its step along the trail, the sled's box, what it blocks of a fall, and the cow, sled, log and lead drawn.
  - `src/warehouse.rs`: the drop zone below the door, delivering the piece carried or the sled's log into stock up to its `capacity` (D24), and the woodpile that shows the stock.
  - `src/orders.rs`: the orders board (D16, D26): `Order`, `fill`, which takes an order's pieces from stock, pays and draws the next order from the `Rng`, `top_up`, the stock by `kinds`, `sell_scrap`, and the pay and scrap rates.
  - `src/shop.rs`: the shop (D26): `Item` (the cow, the bigger warehouse), prices, `buy` and what is `owned`.
  - `src/menu.rs`: the warehouse's menu (D26): `Menu` and its `Tab`s (orders, stock, shop), opening it with `a` in the drop zone, its step with the buttons alone, `offer`, what `a` would do on the row picked, its `rows` as text, and its drawing in screen space under the hint bar.
  - `src/hud.rs`: the hint bar along the bottom (D25): `hints`, what the keys do right now, and its drawing in screen space, last.
  - `src/rail.rs`: the rail line and its train (D28): `Rail` (the schedule, the train out, the puffs), `Train`, `track`, the train's box and `parts`, `on_track`, the `fences` and `gate` that keep the logger's walk off the closed track and out of the train, the train's step (bells, running, stopping short of what is on the track ahead, pulling away), and the cars, their shadows and the crossing's signals drawn.
  - `src/smoke.rs`: the train's smoke (D28): `Puff`, each with its own `share` of drift and size from a hash, its step, `puff_at`, and the plume drawn over every figure.
  - `src/camera.rs`: the view that follows the logger and stops at the map's edges.
  - `src/scenarios.rs`: the starts the tuning's `start` names: `clearing`, `by_tree`, `behind_tree`, `ready_to_fell`, `fell_blocked`, `tree_felled`, `by_trunk` (beside an 11 m trunk lying east), `cutting` (that, in cut mode), `pieces` (that trunk cut to 2, 3, 3 and 3 m), `carrying` (a 3 m piece, a cell below the drop zone), `stock_full` (that, in the zone, the stock full), `at_warehouse` (in the zone with empty hands, 2, 3, 3 and 3 m in stock, orders for 3 of 3 m, 2 of 2 m and 2 of 4 m, no money), `menu` (that, the menu open), `cow_owned` (the clearing, the cow bought and standing in the yard), `leading` (`by_trunk`, the cow led and behind the logger), `hauling` (that, the trunk on the sled), `train_due` (on the road four cells west of the rails, a train south due in a second), `on_track` (that, standing on the rails at the crossing), `cow_on_track` (that, leading the cow, on the rails behind them), and the helpers that find a tree to fell and stand the logger by it.
- `tuning.toml` holds the tuning: `start`, `bg_color`, `[player]`, `[felling]`, `[bucking]`, `[haul]`, `[warehouse]`, `[orders]`, `[shop]`, `[cow]`, `[rail]` and `[hud]`. `assets/` holds `palette.txt` (32 colors, the most there can be, each material a ramp), `logger.sprites` (the logger, their cap, their shadow and the axe), `world.sprites` (pines and their stumps, the pieces of a lying trunk, the warehouse, rails, scatter, and the shadows of pines and stumps), `cow.sprites` (the cow from the side, the front and behind, its shadow and the sled), `train.sprites` (the engine and a flatcar of logs, each running south and north, and the crossing's signal) and `homestead.map`, the one map: 100×70 cells of 8, its ground kinds ranked so look-alikes meet, a `t` for each pine's trunk, a `C` where the cow arrives, and an `S` for each of the crossing's two signals.
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys.
- The mouse is read only by a game that sets `Game::POINTER`: then `Input` has the left, right and middle buttons and the pointer in canvas pixels, and scripts write it as `mouse_left@120,40`. The guide has the rest.
- `tests/dependencies.rs` checks the dependencies, `tests/world.rs` the assets, starts, determinism, camera, draw order and shadows, `tests/player.rs` walking and collision, `tests/trees.rs` the tree grid, looks and who is drawn over whom, `tests/felling.rs` chopping, the fall, what blocks it, and walking over stumps and trunks, `tests/bucking.rs` cut mode, the mark, cuts and the pieces' lengths, `tests/haul.rs` lifting, the limit, the heavy walk and putting down, `tests/warehouse.rs` delivery, the full stock and the drop zone, `tests/orders.rs` filling an order, a short one refused, the board's refill, scrap and pay, `tests/shop.rs` buying, a purchase refused and the bigger warehouse, `tests/menu.rs` the menu with the buttons alone, its rows as text and its drawing, `tests/cow.rs` the lead, the trail, the sled's load, its speed, putting down and delivering it, and a whole log brought home from `cow_owned`, `tests/rail.rs` the track, the schedule, the train's run, the signals, the closed track, the train waiting for the logger or the cow and sled, and its smoke seen from the door, and `tests/hud.rs` the hint bar's lines in each moment. `tests/common/mod.rs` has their helpers, `priced` among them, the tuning with the prices the menu's tests count in, and `walk_to`, which walks the logger to a cell round what is solid.
- `docs/design.md` is what the game is, with each part tagged Decided, Proposed or Open. `docs/decisions.md` is why each call was made and what was turned down. `docs/plan.md` is the milestones and, at its top, the status.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for every system from it.

## Working rules

- Read the status at the top of `docs/plan.md` before any code, and bring it up to date before the session ends.
- Build only on the design's Decided parts. Ask the designer before building on a Proposed one, then record the answer in `docs/design.md` and `docs/decisions.md`.
- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
