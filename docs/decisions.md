# Logger: decisions

Each call about the design: what it is, why, and what was turned down. [design.md](design.md) cites these by number.

**Decided** means the designer chose it. **Proposed** means it came out of design talk and has not been confirmed: ask before building on it. When one is settled, change its status here and in design.md, and keep the entry, with what was turned down, so it is not argued again. Add new calls at the end, never renumber.

## D1. A top-down 2D logging game about progression

**Decided.** You start with an axe, fell a tree, cut it smaller and take it to your warehouse. Purchases move you from carrying by hand to a cow, a small truck and a tractor.

## D2. No physics

**Decided.** Physics brings bugs and extra code, and a load that tumbles, snags or wedges is frustrating, which works against the cozy feel.

- Trunks fall onto grid cells chosen in advance (D17). Towed things follow their puller's path and do not collide.
- The engine's `physics` crate is not used.

Turned down: a felled tree that can get stuck in a ravine. It needs simulation, and it is the kind of frustration this rules out.

## D3. You drive every vehicle; nothing is automated

**Decided.** Getting a tractor does not mean it works on its own: you still drive it. It stays satisfying because you see much more progress for the same effort.

Turned down: equipment that removes the player's job, which leaves the late game with nothing to do.

## D4. One premade map

**Decided.** A single map made by hand lets the difficulty be placed with control, such as a bridge in a fixed spot.

## D5. The warehouse is a menu, not a place

**Decided.** You do not control the warehouse directly, and it barely needs showing. It offers a few simple upgrades for its size, the orders to browse and new equipment to buy.

## D6. The bridge is broken, in a fixed place, and you pay to repair it

**Decided.**

**Proposed** addition: a shallow ford nearby that you can cross on foot or with the cow. You reach the far bank early but can bring back only what an animal can drag. Then the repair buys throughput, a truck across, not the existence of a place you have never seen.

Turned down: a pure pay-to-unlock gate, since the far side is abstract until you stand on it.

## D7. A railroad already crosses your land; late in the game you buy a station far away

**Decided.** The rail line is there from the start. Late in the game, far from the warehouse, you buy a station to ship wood back.

**Proposed**:

- The line is in view from the starting area, so trains pass while you drag logs by hand: a goal shown without a word.
- The station moves logs, not you. A train comes on a schedule, you load a flatcar before it arrives, the load turns up at the warehouse, and you still drive back. "The train is due in four minutes: one more tree, or seal the car now?" is a choice the world gives you.

Turned down: the station as a fast-travel point for the player, which turns a place into a menu.

## D8. Nothing left on the ground blocks travel

**Decided** in aim: stumps and debris must not make hauling frustrating.

**Decided** rule (2026-11-29, before M2): stumps are decoration with no collision, so you walk and drive over them. Standing trees block; stumps do not. A stump grinder can be a late, cosmetic purchase for a tidy clearing, never a fix for an obstacle.

## D9. Planting is on a hidden grid, refused up front

**Proposed.** Plantings snap to a grid nobody sees, and each sprite is offset a few pixels at random and varies in size and tint, so it reads as a natural forest. Every tree owns one cell. That gives spacing, room to fell and cheap lookups at once. A taken or too-close cell is refused when you try, with a red ghost outline.

Turned down:

- A radius check: it lets trees be wedged into awkward pockets that are bad to drive through later.
- Trees that stop growing when crowded: it punishes, much later, a choice the player could not see when making it. In a cozy game a sapling that quietly never grows is a betrayal.

## D10. A day and night cycle with no failure state

**Proposed.** The light changes, so hours feel like they pass and the far map has a mood at dusk. Nothing is lost by staying up. Sleep is an offer: it skips to morning and is where the bookkeeping runs (saplings grow, orders refresh, the game saves). Night shrinks how far you see, so work is slower and less pleasant but still possible, and headlights are a purchase that matters.

Turned down: needing to sleep, or a stamina bar. It is a timer that punishes you for being far from home, which gets annoying on long trips.

## D11. Cabins: a second place to sleep, save and stash logs

**Proposed.** A cabin by far timber is a place to sleep and save, and a small store for logs not yet hauled, so a long trip need not end with a full drive home. Choosing its site, by the good wood or by the rail line, is a real decision.

## D12. The cow's cost is where it can go, not upkeep

**Proposed.** The cow is slow, but it goes where vehicles cannot: the dense woods and the ford.

Settled in part by D27 (2026-11-29): it is slow only with a log on its sled, and it goes through the dense woods because it follows your trail and collides with nothing. The ford waits for the river (M12) and stays *Proposed*, as does that it needs no feeding.

Turned down: a cow that needs feeding. It is a stamina bar by another name, the same upkeep D10 turns down.

## D13. Every tool keeps a use

**Proposed.** If the truck makes the cow pointless, buying the cow feels wasted. Give each one ground or a job the next cannot do: the cow in the dense woods and the ford, the truck on roads.

## D14. Cutting and hauling are two tracks bought in turn

**Proposed.** Cutting (axe, bow saw, chainsaw, tractor) and hauling (hand, cow, truck, bridge, rail) are priced so the next purchase is usually on the track that is behind. It closes the midgame gap, where you own a truck but still swing an axe by hand.

## D15. Distance is the difficulty curve

**Proposed.** Trees near home are used up, so you must go farther. Better species grow farther out and better orders ask for them, so you also want to. Each hauling step is faster than the last, so a trip takes about the same time as the distance grows, and the late game is not long empty drives.

Turned down: tree toughness as the difficulty curve. It only makes the same job slower.

## D16. Orders name a species and a length

**Decided** (2026-11-29, before M3). "12 oak, 3 m" makes bucking a puzzle: an 11 m trunk gives three 3 m pieces and a 2 m offcut that sells only as scrap.

## D17. Felling direction is a grid choice with a preview

**Decided** (2026-11-29, before M2). You fell in the direction you face, one of the four, and a ghost shows the cells the trunk will cover whenever you face a tree in reach. A direction is blocked by a standing tree, a building, water, the map's edge, another felled trunk, the rail line (its rails and ballast) or the logger. A blocked ghost is red, and only the last chop is refused: the chops before it land, so you can notch a tree and come round to its other side. You still plan where a tree goes down, without physics (D2).

Turned down: showing the ghost only on the last chop or two, and refusing every chop toward a blocked side.

## D18. Chopping: tap or hold `a`, six chops a pine

**Decided** (2026-11-29, before M2). Each press of `a` facing a tree swings the axe once, about 0.4 s, and holding `a` keeps swinging. A pine takes 6 chops with the axe, about 2.5 s held. The count and the swing's timing are tuning.

Turned down: one press a chop with no repeat (10 chops), and a hold-to-fill bar with no chops shown.

## D19. A meter is 4 pixels

**Decided** (2026-11-29, before M2), the scale half of Open question 5. A meter of trunk is 4 px, half a map cell, so a 0.5 m bucking step is 2 px. Pine trunks are 8 to 11 m by a hash of the tree, 32 to 44 px, 4 to 6 cells. A trunk is a cell wide.

Turned down: 8 px a meter (a pine 64 to 88 px, a quarter of the screen, so felling needs a lot of open room) and 2 px a meter (a felled trunk shorter than the standing tree is drawn).

## D20. Everything standing casts a shadow down and to the right

**Decided** (2026-11-29, after M2), asked for by the designer: buildings, trees and the rest cast shadows. The light is from the top left, as every sprite is shaded, so each shadow falls down and right of what casts it. Every shadow is drawn with `Blend::Darker` (the engine's A100), one shade darker along the ground's own ramp, all in one run after the ground, so two that overlap darken once and every figure stands over them. A pine casts a patch round its foot reaching right past its canopy (`pine_shadow`); a stump a small one (`pine_stump_shadow`); the warehouse its own sprite drawn 4 px right and 3 down, so a band shows along its right side and under its front; a lying trunk its box a pixel down and right (as since M2). A tree's shadow stays put while the tree shakes and is never flipped, since the light does not move. The logger keeps the round shadow under their feet the designer saw in M1.

Turned down: each tree's own sprite drawn darker and offset, as the warehouse is (most of it hides under the canopy, so it reads as an outline, not a shadow on the ground); a translucent black (leaves the palette).

## D21. Diagonals move a pixel a step on both axes

**Decided** (2026-11-29, after M2), the designer's answer when diagonal walking still jittered. The logger walks in eight directions, and on a diagonal moves one pixel every step on x and on y together, as smooth as a straight line, so a diagonal is faster than a straight line by the square root of two (85 px/s along it against 60). The body and the camera move in whole pixels, so a speed that moves on some steps and not others makes the whole world hitch under the camera: the 40 px/s an axis chosen after M1, two pixels in three steps, hitched 20 times a second.

Turned down: a pixel every other step on both axes (an even beat too, but a diagonal 30% slower than a straight line), and walking in four directions only.

Fixed after M4, when the designer saw a loaded diagonal stutter: at 30 px/s, half a pixel a step, the map's `move_body` rounds a half up, so a step going up or left lands a frame later than one going down or right, and a diagonal up and right or down and left stepped x and y on alternate frames. The walk now keeps its own beat, a count of sixtieths of a pixel shared by both axes, and gives the map whole pixels only, so both axes step on the same frames every way. Speeds are whole pixels a second.

## D22. Bucking: cut mode, a mark in half meters, swings to cut

**Decided** (2026-11-29, before M3). Standing on or facing a trunk with no tree in reach, `a` opens cut mode and the logger stands still. A mark lies across the trunk at the half meter nearest them; the arrows along the trunk slide it a half meter a press, repeating when held, and it steps over cuts already made, so one mode cuts a whole trunk at 3, 6 and 9 m. A cut takes 3 swings of the axe at the mark, holding `a` keeps swinging, and moving the mark starts the count again, so a faster tool (the bow saw) has something to speed up. `b` leaves. Beside the mark, the lengths of the two pieces it would make, as text in the 8×8 font, and a tick each meter from the cut or end before it. Order lengths join the ticks in M5.

Chosen while building it, not asked: a piece can be cut again down to 0.5 m, but the crown's tip, an 8 px sprite, is never cut shorter than 2 m; a cut keeps the trunk's id on the butt side and gives the tip side a new one; after a cut the mark rests on it, and `a` does nothing until it moves.

Turned down: no mode, the mark under the logger's feet as they walk along the trunk; one press cutting at once; meter ticks alone, or the mark alone.

## D23. Carrying by hand: one piece, by weight, slow when heavy

**Decided** (2026-11-29, before M4). The logger carries one piece at a time on the shoulder. A piece weighs its length times its species' weight a meter, and the limit lets a pine piece of up to 4 m lift, so a felled pine (8 to 11 m) must be bucked before it is carried, and a heavier species carries shorter. Over half the limit, a pine piece over 2 m, the logger walks at half speed: 30 px/s along an axis and 30 on each axis on a diagonal, the only slower speeds with an even beat (D21). A light piece costs nothing.

`a` was already cut mode's at a trunk (D22), so at a piece a tap of `a` opens cut mode and holding it 0.3 s lifts the piece; cut mode now opens when `a` is let go. Every piece can still be cut, however short.

Chosen while building it, not asked: a piece held too heavy is refused out loud (`lift_refused`) and letting go then opens nothing; carrying, the logger neither chops nor cuts; `b` puts the piece down from the edge of the cell under their feet, the way they face, refused where a fall would be blocked, onto any cell another piece lies on included, with a ghost showing where it would lie.

Turned down: several pieces stacked up to a total weight; half speed for any load, or no slowdown; `a` lifting any piece light enough, which would leave such a piece uncuttable by hand.

## D24. Stock counts pieces; the drop zone is in front of the door

**Decided** (2026-11-29, before M4). The warehouse's stock holds up to 12 pieces of any length to start, since orders count pieces (D16). Carrying a piece inside the drop zone, a patch of the yard in front of the door outlined on the ground, `a` puts it into stock; a full warehouse refuses it (`stock_full`). Capacity upgrades come with the shop (M5).

Chosen while building it, not asked: the zone is 4 cells by 2 right below the door; stock shows as a woodpile of its pieces beside the warehouse, two stacks of six.

Turned down: capacity in meters, 40 m to start.

## D25. A hint bar names what the keys do now

**Decided** (2026-11-29, after M4), asked for by the designer so a player knows what to press. One line of text on an ink band along the bottom of the screen lists the actions open right now, each key in yellow and its words in cream, and changes as the logger moves: "Z chop" at a tree, "Z cut  hold Z lift" at a piece, "Z cut here  <> move mark  X done" in cut mode, "Z deliver 3/12  X put down" in the drop zone. Where nothing can be done it says why: "blocked: fell another way", "too heavy to lift", "stock full 12/12". An action that would be refused is not offered. Keys are named as the window and the web page read them, Z for `a` (Space too) and X for `b`, since a keyboard player does not know `a` is Z. It shows whenever there is something to do and is hidden otherwise; `hints = false` under `[hud]` in the tuning turns it off.

Turned down: a label over the logger's head, which covers trees and cut mode's lengths; the buttons' own names, A and B; hints that fade once an action has been done a few times.

## D26. The warehouse menu: orders filled whole and replaced at once, scrap, and a shop of two

**Decided** (2026-11-29, before M5), the designer's answers to four questions.

- **Scrap.** Any piece in stock sells as scrap from the menu, at a low rate a meter, about a fifth of an order's, so offcuts never clog the stock.
- **The board before there are mornings.** It always shows 3 orders, and a filled one is replaced at once by a new one drawn from the seeded `Rng`. The morning refresh (D10, *Proposed*) is added on top in M8.
- **Filling.** All at once: an order is filled only when the stock holds its whole count, takes those pieces and pays in full. Counts stay well under the stock's 12.
- **The shop's first items.** The cow and its sled, which is only owned until M6 builds it, and a bigger warehouse, 12 pieces to 18, so money has a use that can be felt in M5.

Chosen while building it, not asked:

- The menu opens with `a` in the drop zone with empty hands, when no tree is in reach and no piece is at hand (a piece lying in the zone keeps `a` for cutting and lifting). Open, the logger stands still. Three tabs, orders, stock and shop, turned with left and right, round the ends; up and down pick a row and stop at the ends; `a` acts once a press; `b` closes. The money shows in the menu only.
- An order asks for 2 to 4 pieces of 2, 2.5, 3, 3.5 or 4 m of pine, the lengths one person carries, and no two orders on the board ask for the same length. It pays $10 a meter. A piece counts for an order by its species and its exact length, with the crown's tip or without, and the first such pieces in stock are taken.
- Scrap is $2 a meter of pine, sold one piece a press from the stock's tab, which lists the stock by kind, shortest first, the last piece in of a kind going first. A kind an order asks for is marked "wanted" and sells all the same.
- The cow is $500 and the bigger warehouse $150. Each is bought once; bought, it reads "owned".
- In cut mode, a yellow tick either side of the trunk marks where a cut would make a piece an order asks for, measured from the cut or end before the mark as the meter ticks are (D22).
- The hint bar names what `a` does on the row picked, or why it does nothing: "need 2 more", "short $380", "owned".

Turned down: no scrap in M5; a hand-written list of orders in a fixed sequence, and a board that runs dry until M8; orders filled piece by piece with their progress kept on the board; a shop of the cow alone.

## D27. The cow is led, follows your trail, and is slow only with a log

**Decided** (2026-11-29, before M6), the designer's answers to four questions. It answers Open question 4 and settles D12 in part and D2's rule for towed things.

- **Moving it.** You lead it. The cow follows the exact trail you walked, the sled behind it. Neither collides with anything, so they cannot snag on trees, and you can walk through them. You take the lead at the cow and can let go to leave it standing.
- **Its speed.** Slow when loaded: leading it with an empty sled you walk at full speed, and with a log on the sled at half speed, the same as carrying a heavy piece. The trip out is not a slog, and a tree comes home in one slow trip where carrying takes four.
- **The ford.** Left to M12. The homestead has no river, so M6 builds the cow in the homestead woods only, and the cow crosses the ford when the river is built.
- **Whole logs.** You put the log down off the sled anywhere, the yard included, and buck it there, a few steps from the door. It can also go into stock whole from the drop zone, as one piece, where for now it only sells as scrap.

Chosen while building it, not asked:

- Bought, the cow stands in the yard left of the door. `a` at it takes the lead, with empty hands, no tree in reach and no piece at hand, which have `a` first. `b` with empty hands and an empty sled lets go. Leading, you still chop, cut, carry and open the menu.
- The sled takes what you cannot lift. Leading the cow, holding `a` at a piece over your limit (over 4 m of pine) puts it on the sled, a whole trunk too; a piece you can lift goes in your arms as before. So the cow changes nothing about carrying by hand, a sled's load is always a heavy one, and you can bring a log on the sled and a piece in your arms at once. The sled holds one log and has no weight limit.
- `b` puts the sled's log down as a piece carried is put down: from the cell under your feet, the way you face, where the ghost shows, refused where it is blocked. It does not drop where the sled is, which you cannot aim. A piece in your arms is put down or delivered before the sled's log. With a log on the sled, `b` unloads before it lets go, so a loaded cow is never left standing.
- The cow keeps 16 px of trail behind you and the sled 14 behind the cow. The log is drawn from the sled toward where the sled was the log's length ago, so it swings round a turn behind the sled. That is drawing only: on a turn among trees it can show across a tree's foot, under the tree.
- No tree falls on the cow or its sled: they block a fall as the logger's own body does.
- The hint bar says "Z lead cow", "hold Z load sled", "X let go", and "hauling 11 m" when the log has no room to be put down.

Turned down: walking beside the cow, or driving it as a first vehicle, each needing collision of its own, so it could be stopped where you are not; a cow slow whenever it is led; a stream with a ford added to the homestead now; orders for whole logs once you own the cow; a drop zone that refuses a whole log. Not asked, and turned down while building: an empty sled taking any piece, since a light piece on the sled would slow you where carrying it would not.

## D28. The passing train: bells, a closed track, a train that waits, and smoke over the trees

**Decided** (2026-11-30, before M7), the designer's answers to three questions. It answers Open question 8 and settles the part of D7 the homestead's line uses.

- **Who is on the track.** Bells ring at the crossing a few seconds before a train comes. From then until it has passed, the track is closed: no one steps onto it. Anyone already on it, the logger, the cow or its sled, is never hit or pushed: the train stops short of them and waits until the track ahead is clear. A cozy crossing that holds you back, with no physics and no failure.
- **The schedule.** Until M8 brings days, a train passes every 3 minutes, the first 30 s after the start so it is seen early, alternating north and south. Both numbers are tuning.
- **In view from the start.** The map stays: the line is about 56 cells east of the yard, past the edge of the view from the door. The engine trails a long plume of smoke that drifts west over the woods, drawn over everything, so it shows from the yard and you walk east to watch the train.

Chosen while building it, not asked:

- The track is the rail cells, two wide, the map's whole height. The ballast either side is open. The gate is a rule of the logger's walk: a step that would newly put their feet's box on the closed track, or on the train, is not taken, axis by axis, so they slide along the edge. Stepping off, or along it, is always allowed. The cow and sled follow the trail and never step onto the track by themselves.
- A train is a steam engine and four flatcars of logs, 12 px wide and 156 long, at 120 px/s, 2 px a step. It enters from beyond the map's edge, so it is never seen appearing, and leaves past the other. It slows to 1 px a step within 32 px of where it must stop, stops 12 px short of whatever is on the track ahead, and pulls away again at 1 px a step for half a second.
- Red signals stand at the crossing's corners and flash while the track is closed.
- A puff of smoke leaves the funnel every 2 steps while the engine is on the map and drifts about 40 px/s west for 9 s, swelling over the first third of its life to a radius of about 7 and thinning over the last. Each puff takes its own share of the drift and the size from a hash of its count, not the `Rng`, so the plume billows and the orders' draws stay as they were. It is drawn over every figure of the world, a stone-gray circle with a cream core while young, in the palette. `Blend::Lighter` was tried in thought and dropped: it steps the pines' lightest green not at all, so the smoke would vanish over the canopy. The plume reaches the view from the door.
- The train keeps puffing while it is held, so its smoke gathers over the crossing.
- A train due while the last is still out waits for it to leave.
- The hint bar adds "train passing" while the gate holds the logger back.
- Starts `train_due` (the logger on the road four cells west of the rails, a train south due in a second), `on_track` (that, standing on the rails at the crossing) and `cow_on_track` (that, leading the cow, which stands on the rails behind them).

Turned down: a train that just waits, with no warning, which lets the logger hold it for ever with nothing to say the track is closing; a train drawn over whatever is on the track; one that nudges people off it; a train every 90 s or every 6 minutes; moving the line into the view from the yard, which reshapes the clearing.
