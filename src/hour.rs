//! The light at every hour of a late October day: a low sun from the south, dusk, moonlight and mist, dawn.

use crate::noise::{lerp, smoothstep};
use glam::Vec3;
use hearth_render::{Fog, PointLight, Scene, Sky, Sun};
use std::f32::consts::{PI, TAU};

/// Sunrise and sunset, late October.
pub const RISE: f32 = 6.8;
pub const SET: f32 = 17.2;

/// What people light after dark.
#[derive(Clone, Default)]
pub struct Lamps {
    /// Fires and torches: place and size.
    pub fires: Vec<(Vec3, f32)>,
    /// The scene's objects that are windows with someone home.
    pub windows: Vec<usize>,
}

/// How high the sun stands, about -1 (midnight) to 0.5 (noon), 0 on the horizon.
pub fn sun_height(hour: f32) -> f32 {
    let mid = (RISE + SET) * 0.5;
    let c = ((hour - mid) / 24.0 * TAU).cos();
    let edge = ((SET - RISE) * 0.5 / 24.0 * TAU).cos();
    if c > edge { (c - edge) / (1.0 - edge) * 0.5 } else { (c - edge) / (1.0 + edge) }
}

/// 0 by day, 1 deep in the night.
pub fn night(hour: f32) -> f32 {
    smoothstep(0.02, -0.16, sun_height(hour)).max(0.0)
}

/// Lights a scene for the hour. `fires` burn brighter in the dark.
pub fn light(s: &mut Scene, hour: f32, lamps: &Lamps) {
    let fires = &lamps.fires;
    let h = sun_height(hour);
    let dark = night(hour);
    // east in the morning, south at noon, west in the evening
    let round = (hour - 12.0) / 12.0 * PI;
    let toward = Vec3::new(-round.sin(), -round.cos(), 0.0);
    let sun = (toward + Vec3::Z * (h * 1.25).max(0.03)).normalize();
    let low = 1.0 - smoothstep(0.02, 0.3, h);
    if dark < 0.85 {
        let c = Vec3::new(1.0, 0.90, 0.75).lerp(Vec3::new(1.0, 0.50, 0.22), low);
        s.sun = Some(Sun { direction: -sun, color: c.to_array(), intensity: 2.9 * smoothstep(-0.05, 0.14, h) });
    } else {
        // the moon, near full, high in the south-west
        s.sun = Some(Sun { direction: Vec3::new(0.45, 0.55, -0.70).normalize(), color: [0.42, 0.55, 0.85], intensity: 0.95 });
    }
    if dark < 0.85 {
        s.sky = Some(Sky { physical: true, clouds: 0.55, ground: [0.24, 0.22, 0.18], stars: dark * 1.5, moon: dark, ..Sky::default() });
    } else {
        s.sky = Some(Sky { zenith: [0.010, 0.016, 0.032], horizon: [0.022, 0.032, 0.052], ground: [0.020, 0.024, 0.032], stars: 1.6, moon: 0.0, ..Sky::default() });
    }
    let mist = dark.max(1.0 - smoothstep(0.0, 0.22, h));
    let day = Vec3::new(0.55, 0.60, 0.66).lerp(Vec3::new(0.62, 0.44, 0.33), low * 0.6);
    s.fog = Some(Fog { color: day.lerp(Vec3::new(0.014, 0.020, 0.034), dark).to_array(), density: lerp(0.00055, 0.0052, mist), height_falloff: lerp(0.004, 0.03, mist), base_height: 0.0, max: 0.96, sun_glow: 0.25 });
    s.exposure = lerp(1.05, 2.3, dark) + 0.45 * low * (1.0 - dark);
    // candles and hearths behind the shutters, from dusk until folk are abed
    let up = smoothstep(16.4, 17.6, hour) * (1.0 - 0.8 * smoothstep(21.0, 23.0, hour)) + smoothstep(5.0, 5.8, hour) * (1.0 - smoothstep(7.0, 7.8, hour));
    for k in &lamps.windows {
        s.objects[*k].material.emissive = [1.5 * up, 0.62 * up, 0.17 * up];
    }
    let flicker = |k: usize| 0.86 + 0.14 * ((s.time * 9.0 + k as f32 * 2.3).sin() * (s.time * 13.7 + k as f32).cos());
    s.lights = fires.iter().enumerate().map(|(k, (p, size))| PointLight { position: *p, color: [1.0, 0.48, 0.16], intensity: 16.0 * size * flicker(k), range: 13.0, spot: None, shadows: k < 2, size: 0.15, along: Vec3::ZERO, across: Vec3::ZERO }).collect();
}
