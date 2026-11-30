# Hitches and zigzags: a walking body under a following camera

From the game Logger (`clanker-games/clanker-logger`), engine rev `0c72b43`, for Clanker Engine to decide whether its docs should change. The engine has no bug here. These are two ways a game following the guide's examples ends up with walking that looks wrong, and nothing in the guide warns about either.

## The setup

A top-down game: the player is a `Body` moved by `map.move_body`, with the camera centered on the body's feet every step. This is the guide's own pattern (Maps and collision; the room toy's walk):

```rust
let way = vec2(input.axis_x(), input.axis_y()).normalized();
map.move_body(&mut body, way * speed * DT);
camera = feet - vec2(160.0, 90.0);   // feet in whole pixels
```

A `Body` moves in whole pixels and keeps the fraction in `rem`, one value per axis. Because the camera locks to the body's whole-pixel position, the player stays still on screen and the whole world moves instead. So any step where the body moves an uneven amount shows up as the whole screen jumping.

The person playing reported "a weird shake when moving along x and y". There were two separate causes.

## 1. Hitches: a speed that is not a whole number of pixels a step

At 56 px/s the body moves 0.933 px a step. The fraction builds up, and every 15th step the body does not move at all. Under a following camera, the world scrolls 1 px a frame and then stops for one frame, four times a second. It reads as a stutter.

Working the engine's rule (`rem + delta`, rounded with `floor(v + 0.5)`, the rest kept) over 60 steps from rest:

| Speed along an axis | Steps with no move in 60 |
|---|---|
| 56 px/s (0.933 a step) | 4, at steps 7, 22, 37, 52 |
| 60 px/s (1 a step) | 0 |

Any speed whose `speed × DT` is not a simple fraction gives an uneven beat. Speeds like 60 (1 px a step), 30 (1 in 2) or 40 (2 in 3) repeat a short, even pattern that the eye reads as smooth.

## 2. Zigzag: on a diagonal, x and y step on different frames

`rem.x` and `rem.y` are separate. When a diagonal starts, they usually hold different fractions, left over from walking straight or from a wall that zeroed one of them. With the same speed on each axis, the two axes then cross the half-pixel line on different steps. The body moves x on one step and y on the next: a staircase, not a line. Under the camera the world shakes sideways and up-down in turn.

The same rule, at the guide's normalized diagonal for 56 px/s (39.6 px/s an axis), over 60 steps. `X` moves both axes, `x` or `y` moves one, `.` moves neither:

```
rem.x 0.3, rem.y 0   XxyXxyXxyXxyXxyXxyX.XX.XxyXxyXxyXxyXxyXxyXxyXxyXxyXxyXxyXxyX   36 of 60 steps move one axis
rems equal           X.XX.XX.XX.XX.XX.XX.XX.X.XX.XX.XX.XX.XX.XX.XX.XX.XX.XX.XX.XX
```

Even with the rems equal, 0.66 px a step has an occasional hiccup (`X.X.XX` around step 23). At 40 px/s an axis it is a clean `X.XX` repeated.

## What Logger does

```rust
// Speeds for an even beat: 60 px/s along an axis, 40 px/s an axis on a diagonal
// (40 × √2 ≈ 56.6, close to the straight speed).
let diagonal = x != 0.0 && y != 0.0;
if diagonal && way != player.way {
    // A diagonal starts: give y the same fraction as x, so they step together.
    player.body.rem.y = player.body.rem.x * x * y;
}
let speed = if diagonal { tuning.diagonal_speed } else { tuning.speed };
map.move_body(&mut player.body, vec2(x, y) * speed * DT);
```

These tests now guard it:

- holding an arrow for 40 steps moves the feet exactly 1 px on every step;
- holding a diagonal, starting with `rem.x = 0.3` and `rem.y = 0`, moves either both axes or neither on every step, and both on 2 of every 3.

Both are in `clanker-logger/tests/player.rs`.

## What the engine might change

Options, from smallest to largest:

1. **A note in the guide**, beside "A body is a box that walls stop" or wherever a camera follows a body. Under a camera that follows a body, choose speeds whose `speed × DT` is a simple fraction of a pixel (1, 1/2, 2/3). On a diagonal, a normalized vector gives an irregular beat, and two unequal `rem`s step the axes on different frames. Give the axes the same fraction when a diagonal starts.
2. **The room toy's walk** follows the guide's `normalized()` pattern and has both problems. It does not show, because the room toy has no following camera: the figure moves and the room stays still, so a missed pixel is a much smaller visual change.
3. **A check like the jitter test the guide already describes** for crowds: over a few hundred steps of held input, count steps where a held axis does not move, or where only one axis of a held diagonal moves. That would let `sim` or a test flag the problem without anyone seeing it.
4. **Something in `Body`**, such as a way to move both axes as one fraction along a direction, if the engine prefers to solve it once. Logger's fix is a few lines in game code, so this is the least needed.
