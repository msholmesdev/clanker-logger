//! The camera: the view follows the logger, centered on their feet, and stops at
//! the map's edges so nothing past them shows.

use engine::prelude::*;

use crate::map_rect;

/// The size of the view: the canvas.
pub const VIEW_W: f32 = CANVAS_W as f32;
pub const VIEW_H: f32 = CANVAS_H as f32;

/// The top-left of the view that centers `feet`, held inside the map. A map
/// smaller than the view on an axis is centered on it instead.
pub fn follow(feet: Vec2, map: &Map) -> Vec2 {
    let area = map_rect(map);
    let axis = |want: f32, lo: f32, size: f32, view: f32| {
        if size <= view {
            (lo - (view - size) / 2.0).round()
        } else {
            want.clamp(lo, lo + size - view).round()
        }
    };
    vec2(
        axis(feet.x - VIEW_W / 2.0, area.x, area.w, VIEW_W),
        axis(feet.y - VIEW_H / 2.0, area.y, area.h, VIEW_H),
    )
}

/// The part of the world the view shows.
pub fn view(camera: Vec2) -> Rect {
    Rect::new(camera.x, camera.y, VIEW_W, VIEW_H)
}

/// The view is in whole pixels and inside the map.
pub fn check(camera: Vec2, map: &Map) -> Result<(), String> {
    if camera.x.fract() != 0.0 || camera.y.fract() != 0.0 {
        return Err(format!(
            "the camera at ({}, {}) is not on a whole pixel",
            camera.x, camera.y
        ));
    }
    if !map_rect(map).contains_rect(view(camera)) {
        return Err(format!(
            "the camera at ({}, {}) shows past the map's edge",
            camera.x, camera.y
        ));
    }
    Ok(())
}
