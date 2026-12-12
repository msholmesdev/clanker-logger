//! The night's lights (D80, D93). The engine's lights add (its rule 16): two
//! lights on one spot are twice as bright. So `clock::draw_lights` opens the
//! layer with the engine's most, `DrawList::lights_max` (its A148), at
//! `light_max` over the ambient: however many lights fall on a pixel, it gets
//! no more than one full light. Every light goes down whole, so a lantern
//! under a lamp is no brighter than the lamp, and the headlights' beam runs
//! through a lamp's pool to its full reach.

use engine::prelude::*;

/// One light to put down: what `DrawList::light` and its builder take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    pub at: Vec2,
    pub radius: f32,
    pub color: Color,
    pub bands: u32,
    pub dither: bool,
    /// The way it points and the half angle either side, in radians, for a
    /// beam; none lights every way.
    pub cone: Option<(f32, f32)>,
    pub tag: &'static str,
    pub id: u32,
}

impl Spec {
    /// A light every way, of `bands` bands, dithered.
    pub fn round(at: Vec2, radius: f32, color: Color, bands: u32, tag: &'static str, id: u32) -> Spec {
        Spec { at, radius, color, bands, dither: true, cone: None, tag, id }
    }

    /// This light as a beam: `direction` and `half` its half angle.
    pub fn beam(self, direction: f32, half: f32) -> Spec {
        Spec { cone: Some((direction, half)), ..self }
    }

    /// This light undithered.
    pub fn plain(self) -> Spec {
        Spec { dither: false, ..self }
    }
}

/// Puts `spec` down whole into `d`'s open light layer.
pub fn put(d: &mut DrawList, spec: Spec) {
    let light = d.light(spec.at, spec.radius, spec.color).bands(spec.bands);
    let light = if spec.dither { light.dither() } else { light };
    let light = match spec.cone {
        Some((direction, half)) => light.cone(direction, half),
        None => light,
    };
    light.tag(spec.tag, spec.id);
}
