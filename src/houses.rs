//! Timber-framed houses, stone ranges and the things that stand about them. Every house's front faces -Y in its own
//! space, its doorstep at y = -d/2, the ground at z 0.

use crate::mesh::{at, Mat, Parts};
use crate::noise::rand2;
use crate::walls::{panel, Hole};
use glam::{Mat4, Vec3};

pub struct House {
    pub w: f32,
    pub d: f32,
    pub storeys: u32,
    pub roof: Mat,
    pub chimney: bool,
    pub seed: i32,
}

/// A timber-framed house: a rubble plinth, daub panels between dark oak posts, rails and curved-looking braces, upper
/// storeys jettied out over the street on their joists, shuttered windows, and a steep roof.
pub fn timber(p: &mut Parts, a: Mat4, h: &House) {
    let r = |k: i32| rand2(h.seed, k, 41);
    let wall = if r(0) < 0.55 { Mat::Daub } else { Mat::Limewash };
    let plinth = 0.45;
    // the plinth goes well down, so a slope never shows under it
    p.wall(Mat::Rubble, a * at(0.0, 0.0, plinth * 0.5 - 1.2), Vec3::new(h.w + 0.24, h.d + 0.24, plinth + 2.4));
    let sh = 2.45;
    let mut z = plinth;
    let (mut w, mut d) = (h.w, h.d);
    for s in 0..h.storeys {
        if s > 0 {
            // the jetty: joist ends under the overhang, then the storey's sill beam
            let n = (w / 0.55) as i32;
            for i in 0..=n {
                let x = -w * 0.5 + 0.1 + (w - 0.2) * i as f32 / n as f32;
                p.beam(Mat::Timber, a * at(x, 0.0, z - 0.09), Vec3::new(0.14, d + 0.86, 0.18));
            }
            d += 0.7;
            w += 0.16;
        }
        p.wall(wall, a * at(0.0, 0.0, z + sh * 0.5), Vec3::new(w, d, sh));
        let bays = (w / 1.55).round().max(3.0) as i32;
        let door = if s == 0 { (r(1) * (bays - 2) as f32) as i32 + 1 } else { -1 };
        for side in [0, 1, 2, 3] {
            // front, back, then the two ends
            let (f, len) = match side {
                0 => (a * at(0.0, -d * 0.5, z), w),
                1 => (a * Mat4::from_rotation_z(std::f32::consts::PI) * at(0.0, -d * 0.5, z), w),
                2 => (a * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2) * at(0.0, -w * 0.5, z), d),
                _ => (a * Mat4::from_rotation_z(-std::f32::consts::FRAC_PI_2) * at(0.0, -w * 0.5, z), d),
            };
            let n = if side < 2 { bays } else { (d / 1.5).round().max(2.0) as i32 };
            frame(p, f, len, sh, n, if side == 0 { door } else { -1 }, h.seed * 7 + side + s as i32 * 13);
        }
        z += sh;
    }
    // the roof, its gables framed too
    let rise = d * 0.62 + 0.5;
    let over = 0.45;
    let ra = a * at(0.0, 0.0, z);
    let thick = if h.roof == Mat::Thatch { 0.34 } else { 0.09 };
    // the slope carried on past the walls to the eaves
    let drop = over * rise / (d * 0.5);
    p.roof(h.roof, ra * at(0.0, 0.0, -drop + 0.02), w + 0.7, d + over * 2.0, rise + drop, thick, 0.10 + r(3) * 0.12);
    for s in [-1.0f32, 1.0] {
        p.gable(wall, ra, s * w * 0.5, d, rise - 0.12, s);
        let g = ra * at(s * (w * 0.5 + 0.03), 0.0, 0.0);
        p.beam(Mat::Timber, g * at(0.0, 0.0, rise * 0.45), Vec3::new(0.12, 0.17, rise * 0.9));
        p.beam(Mat::Timber, g * at(0.0, 0.0, rise * 0.4), Vec3::new(0.12, d * 0.58, 0.16));
        let lean = (rise / (d * 0.5)).atan();
        for t in [-1.0f32, 1.0] {
            let len = (rise * rise + d * d * 0.25).sqrt();
            p.beam(Mat::Timber, ra * at(s * (w * 0.5 + 0.33), t * d * 0.25, rise * 0.5 - 0.05) * Mat4::from_rotation_x(-t * lean), Vec3::new(0.07, len + 0.5, 0.24));
        }
    }
    if h.roof == Mat::Thatch {
        // the ridge's block of thatch, pegged with hazel
        let cap = ra * at(0.0, 0.0, rise + 0.16);
        for t in [-1.0f32, 1.0] {
            p.cube(Mat::Thatch, cap * Mat4::from_rotation_x(-t * 0.85) * at(0.0, t * 0.3, 0.04), Vec3::new(w + 0.74, 0.72, 0.16));
            p.beam(Mat::Bark, cap * Mat4::from_rotation_x(-t * 0.85) * at(0.0, t * 0.5, 0.13), Vec3::new(w + 0.6, 0.03, 0.03));
        }
    }
    if h.chimney {
        let x = (r(4) - 0.5) * w * 0.5;
        let top = z + rise + 1.0;
        p.cube(Mat::Rubble, a * at(x, d * 0.16, (z + top) * 0.5), Vec3::new(0.95, 0.85, top - z));
        p.cube(Mat::Ashlar, a * at(x, d * 0.16, top), Vec3::new(1.12, 1.02, 0.16));
        p.tube(Mat::Dark, a * at(x, d * 0.16, top), 0.26, 0.26, 0.1, 10, true);
    }
}

/// One side of a storey: sill, rail, plate, posts, braces, and in its bays windows and perhaps the door. The wall's
/// face is y = 0, looking along -Y.
fn frame(p: &mut Parts, f: Mat4, len: f32, h: f32, bays: i32, door: i32, seed: i32) {
    let (t, out) = (0.19, 0.055);
    let bay = len / bays as f32;
    let jig = |k: i32| (rand2(seed, k, 43) - 0.5) * 0.05;
    for (z, thick) in [(t * 0.5, t), (h * 0.44, t * 0.8), (h - t * 0.5, t)] {
        if z > t && z < h - t && door >= 0 {
            // the middle rail stops either side of the door
            for (a, b) in [(-len * 0.5, -len * 0.5 + door as f32 * bay), (-len * 0.5 + (door + 1) as f32 * bay, len * 0.5)] {
                if b - a > 0.2 {
                    p.beam(Mat::Timber, f * at((a + b) * 0.5, 0.0, z), Vec3::new(b - a, out * 2.0, thick));
                }
            }
        } else {
            p.beam(Mat::Timber, f * at(0.0, 0.0, z) * Mat4::from_rotation_y(jig(90) * 0.1), Vec3::new(len + 0.12, out * 2.2, thick));
        }
    }
    for i in 0..=bays {
        let wide = if i == 0 || i == bays { 0.25 } else { 0.17 };
        p.beam(Mat::Timber, f * at(-len * 0.5 + i as f32 * bay + jig(i), 0.0, h * 0.5) * Mat4::from_rotation_y(jig(i + 20) * 0.35), Vec3::new(wide, out * 2.4, h));
    }
    for (i, s) in [(0, 1.0f32), (bays - 1, -1.0)] {
        if i != door && bays > 1 {
            let x = -len * 0.5 + (i as f32 + 0.5) * bay;
            let hh = h * 0.5;
            p.beam(Mat::Timber, f * at(x, 0.0, h * 0.72) * Mat4::from_rotation_y(-s * (bay / hh).atan()), Vec3::new(0.15, out * 1.8, (bay * bay + hh * hh).sqrt() * 0.92));
        }
    }
    for i in 0..bays {
        let x = -len * 0.5 + (i as f32 + 0.5) * bay;
        if i == door {
            p.cube(Mat::Dark, f * at(x, 0.0, 0.98), Vec3::new(1.02, 0.06, 1.96));
            p.cube(Mat::Door, f * at(x, -0.035, 0.96), Vec3::new(0.94, 0.06, 1.88));
            p.beam(Mat::Timber, f * at(x, -0.03, 2.02), Vec3::new(bay, 0.16, 0.17));
            for z in [0.45, 1.5] {
                p.cube(Mat::Iron, f * at(x - 0.12, -0.075, z), Vec3::new(0.66, 0.02, 0.06));
            }
            p.wall(Mat::Ashlar, f * at(x, -0.42, -0.22), Vec3::new(1.3, 0.75, 0.3));
        } else if i > 0 && i < bays - 1 && rand2(seed, i + 50, 44) < 0.62 {
            window(p, f * at(x, 0.0, h * 0.68), (bay * 0.5).min(0.72), 0.72, seed + i);
        }
    }
}

/// An unglazed window: a dark opening with a mullion, a frame and plank shutters standing open or shut.
fn window(p: &mut Parts, f: Mat4, w: f32, h: f32, seed: i32) {
    let home = rand2(seed, 11, 46) < 0.45;
    p.cube(if home { Mat::Lit } else { Mat::Dark }, f * at(0.0, 0.0, 0.0), Vec3::new(w, 0.05, h));
    p.beam(Mat::Timber, f * at(0.0, -0.03, 0.0), Vec3::new(0.05, 0.07, h));
    for s in [-1.0f32, 1.0] {
        p.beam(Mat::Timber, f * at(s * (w * 0.5 + 0.035), -0.03, 0.0), Vec3::new(0.08, 0.12, h + 0.14));
        p.beam(Mat::Timber, f * at(0.0, -0.04, s * (h * 0.5 + 0.03)), Vec3::new(w + 0.2, 0.15, 0.07));
        let open = rand2(seed, s as i32 + 5, 45);
        let turn = if open < 0.35 { 0.05 } else { 1.7 + open };
        // hung on its outer edge
        p.cube(Mat::Planks, f * at(s * (w * 0.5 + 0.02), -0.075, 0.0) * Mat4::from_rotation_z(s * turn) * at(-s * w * 0.25, 0.0, 0.0), Vec3::new(w * 0.49, 0.035, h));
    }
}

/// A stone building: thick walls with real windows, buttresses, a steep roof.
pub fn stone(p: &mut Parts, a: Mat4, w: f32, d: f32, h: f32, roof: Mat, door_x: f32, windows: i32) {
    let t = 0.8;
    p.wall(Mat::Rubble, a * at(0.0, 0.0, -1.0), Vec3::new(w + 0.3, d + 0.3, 2.3));
    let hole = |i: i32| Hole::arch(-w * 0.5 + w * (i as f32 + 0.5) / windows as f32, h * 0.42, 0.62, h * 0.24);
    let mut front: Vec<Hole> = (0..windows).map(hole).filter(|o| (o.x - door_x).abs() > 1.5).collect();
    front.push(Hole::arch(door_x, 0.0, 1.35, 1.7));
    let back: Vec<Hole> = (0..windows).map(hole).collect();
    let turn = Mat4::from_rotation_z;
    use std::f32::consts::{FRAC_PI_2, PI};
    panel(p, Mat::Stone, Mat::Ashlar, a * at(0.0, -d * 0.5 + t * 0.5, 0.0), w, h, t, &front);
    panel(p, Mat::Stone, Mat::Ashlar, a * turn(PI) * at(0.0, -d * 0.5 + t * 0.5, 0.0), w, h, t, &back);
    for s in [FRAC_PI_2, -FRAC_PI_2] {
        panel(p, Mat::Stone, Mat::Ashlar, a * turn(s) * at(0.0, -w * 0.5 + t * 0.5, 0.0), d - t * 2.0, h, t, &[Hole::arch(0.0, h * 0.4, 1.0, h * 0.26)]);
    }
    // dark inside until its rooms are built
    p.cube(Mat::Dark, a * at(0.0, 0.0, h * 0.5), Vec3::new(w - t * 2.0 + 0.02, d - t * 2.0 + 0.02, h));
    p.arch(Mat::Door, a * at(door_x, -d * 0.5 + 0.35, 0.0), 1.35, 1.7);
    let rise = d * 0.62;
    let ra = a * at(0.0, 0.0, h);
    let drop = 0.35 * rise / (d * 0.5);
    p.roof(roof, ra * at(0.0, 0.0, -drop + 0.02), w - 0.1, d + 0.7, rise + drop, if roof == Mat::Thatch { 0.34 } else { 0.1 }, 0.05);
    for s in [-1.0f32, 1.0] {
        // gable walls rise past the roof with a coping
        p.gable(Mat::Stone, ra, s * w * 0.5, d, rise, s);
        p.gable(Mat::Stone, ra, s * (w * 0.5 - 0.5), d, rise, -s);
        let lean = (rise / (d * 0.5)).atan();
        for k in [-1.0f32, 1.0] {
            let len = (rise * rise + d * d * 0.25).sqrt();
            p.cube(Mat::Ashlar, ra * at(s * (w * 0.5 - 0.22), k * d * 0.25, rise * 0.5 + 0.12) * Mat4::from_rotation_x(-k * lean), Vec3::new(0.62, len + 0.25, 0.3));
        }
        for k in [-1.0f32, 1.0] {
            for (z, o) in [(h * 0.3, 0.85f32), (h * 0.68, 0.5)] {
                p.wall(Mat::Ashlar, a * at(s * (w * 0.5 - 0.35), k * (d * 0.5 + o * 0.5), z), Vec3::new(0.7, o, if z < h * 0.5 { h * 0.6 } else { h * 0.24 }));
            }
        }
    }
}

/// An open shed against a wall (its back at +Y): posts, a sloping roof.
pub fn lean_to(p: &mut Parts, a: Mat4, w: f32, d: f32, back: f32, front: f32, roof: Mat) {
    let n = (w / 2.8).round().max(1.0) as i32;
    for i in 0..=n {
        let x = -w * 0.5 + w * i as f32 / n as f32;
        p.wall(Mat::Timber, a * at(x, -d * 0.5 + 0.15, front * 0.5), Vec3::new(0.22, 0.22, front));
        let slope = ((back - front) / d).atan();
        p.beam(Mat::Timber, a * at(x, 0.0, (back + front) * 0.5 - 0.02) * Mat4::from_rotation_x(slope), Vec3::new(0.14, d + 0.5, 0.17));
    }
    p.beam(Mat::Timber, a * at(0.0, -d * 0.5 + 0.15, front), Vec3::new(w + 0.4, 0.2, 0.22));
    for s in [-1.0f32, 1.0] {
        p.wall(Mat::Planks, a * at(s * w * 0.5, 0.1, front * 0.5), Vec3::new(0.07, d - 0.4, front));
    }
    let slope = ((back - front) / d).atan();
    p.cube(roof, a * at(0.0, -0.1, (back + front) * 0.5 + 0.16) * Mat4::from_rotation_x(slope), Vec3::new(w + 0.6, (d * d + (back - front) * (back - front)).sqrt() + 0.7, if roof == Mat::Thatch { 0.3 } else { 0.08 }));
}

pub fn barrel(p: &mut Parts, a: Mat4) {
    p.tube(Mat::Planks, a, 0.29, 0.36, 0.46, 14, false);
    p.tube(Mat::Planks, a * at(0.0, 0.0, 0.46), 0.36, 0.29, 0.46, 14, true);
    for z in [0.08, 0.36, 0.56, 0.84] {
        let r = 0.36 - (z - 0.46f32).abs() / 0.46 * 0.07 + 0.008;
        p.tube(Mat::Iron, a * at(0.0, 0.0, z - 0.025), r, r, 0.05, 14, false);
    }
}

pub fn crate_box(p: &mut Parts, a: Mat4, s: f32) {
    p.wall(Mat::Planks, a * at(0.0, 0.0, s * 0.5), Vec3::splat(s));
    for x in [-1.0f32, 1.0] {
        for y in [-1.0f32, 1.0] {
            p.beam(Mat::Timber, a * at(x * s * 0.48, y * s * 0.48, s * 0.5), Vec3::new(0.08, 0.08, s + 0.02));
        }
    }
}

pub fn sack(p: &mut Parts, a: Mat4) {
    p.tube(Mat::Sacking, a, 0.27, 0.31, 0.32, 9, false);
    p.tube(Mat::Sacking, a * at(0.0, 0.0, 0.32), 0.31, 0.09, 0.26, 9, false);
    p.tube(Mat::Sacking, a * at(0.0, 0.0, 0.56), 0.07, 0.14, 0.1, 9, true);
}

pub fn wheel(p: &mut Parts, a: Mat4, r: f32) {
    let n = 12;
    for i in 0..n {
        let g = i as f32 / n as f32 * std::f32::consts::TAU;
        let f = a * Mat4::from_rotation_y(g);
        p.cube(Mat::Timber, f * at(0.0, 0.0, r - 0.05), Vec3::new(r * 0.56, 0.08, 0.11));
        p.cube(Mat::Iron, f * at(0.0, 0.0, r + 0.01), Vec3::new(r * 0.56, 0.085, 0.015));
        p.beam(Mat::Timber, f * at(0.0, 0.0, r * 0.5), Vec3::new(0.05, 0.05, r));
    }
    p.tube(Mat::Timber, a * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2) * at(0.0, 0.0, -0.14), 0.1, 0.1, 0.28, 10, true);
}

/// A two-wheeled cart resting on its shafts.
pub fn cart(p: &mut Parts, a: Mat4, load: bool) {
    let b = a * at(0.0, 0.0, 0.72) * Mat4::from_rotation_y(0.13);
    p.wall(Mat::Planks, b, Vec3::new(2.3, 1.2, 0.07));
    for s in [-1.0f32, 1.0] {
        for z in [0.18, 0.4] {
            p.beam(Mat::Planks, b * at(0.0, s * 0.6, z), Vec3::new(2.3, 0.04, 0.15));
        }
        for x in [-1.1f32, -0.35, 0.4, 1.1] {
            p.beam(Mat::Timber, b * at(x, s * 0.64, 0.22), Vec3::new(0.07, 0.06, 0.62));
        }
        p.beam(Mat::Timber, b * at(1.9, s * 0.45, -0.03), Vec3::new(2.0, 0.08, 0.1));
        wheel(p, a * at(0.0, s * 0.76, 0.6), 0.6);
    }
    p.beam(Mat::Timber, a * at(0.0, 0.0, 0.6), Vec3::new(0.1, 1.5, 0.1));
    if load {
        for (i, (x, y)) in [(-0.7, -0.25), (-0.65, 0.3), (-0.1, 0.0), (0.45, -0.28), (0.5, 0.3)].into_iter().enumerate() {
            sack(p, b * at(x, y, 0.04) * Mat4::from_rotation_x((i as f32 - 2.0) * 0.08));
        }
    }
}

pub fn haystack(p: &mut Parts, a: Mat4, r: f32) {
    p.tube(Mat::Hay, a, r * 1.02, r, r * 0.8, 16, false);
    p.tube(Mat::Hay, a * at(0.0, 0.0, r * 0.8), r, r * 0.62, r * 0.6, 16, false);
    p.tube(Mat::Hay, a * at(0.0, 0.0, r * 1.4), r * 0.62, 0.05, r * 0.6, 16, false);
    p.beam(Mat::Bark, a * at(0.0, 0.0, r * 1.95), Vec3::new(0.08, 0.08, 0.9));
}

pub fn firewood(p: &mut Parts, a: Mat4, w: f32) {
    let r = 0.105;
    let n = (w / (r * 2.0)) as i32;
    for row in 0..6 {
        for i in 0..n - row % 2 {
            let x = -w * 0.5 + (i as f32 + 0.5 + (row % 2) as f32 * 0.5) * r * 2.0;
            let j = rand2(i, row, 47);
            p.tube(Mat::Bark, a * at(x, -0.5 + j * 0.12, r + row as f32 * r * 1.75) * Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2), r * (0.85 + j * 0.2), r * (0.85 + j * 0.15), 1.0, 7, true);
        }
    }
}

pub fn well(p: &mut Parts, a: Mat4) {
    for i in 0..12 {
        let f = a * Mat4::from_rotation_z(i as f32 / 12.0 * std::f32::consts::TAU);
        p.wall(Mat::Ashlar, f * at(1.0, 0.0, 0.42), Vec3::new(0.32, 0.56, 0.84));
    }
    p.tube(Mat::Dark, a, 0.9, 0.9, 0.3, 14, true);
    for s in [-1.0f32, 1.0] {
        p.wall(Mat::Timber, a * at(s * 1.05, 0.0, 1.2), Vec3::new(0.16, 0.16, 2.4));
    }
    p.tube(Mat::Bark, a * at(-1.1, 0.0, 1.75) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2), 0.11, 0.11, 2.2, 9, true);
    p.roof(Mat::Shingle, a * at(0.0, 0.0, 2.3), 2.9, 1.7, 0.75, 0.05, 0.02);
    p.tube(Mat::Planks, a * at(0.35, -1.0, 0.86), 0.13, 0.16, 0.28, 10, false);
}

/// A market stall: a board on trestles under a cloth awning, with something on it.
pub fn stall(p: &mut Parts, a: Mat4, cloth: Mat, goods: i32) {
    for s in [-1.0f32, 1.0] {
        p.beam(Mat::Timber, a * at(s * 1.35, -0.75, 1.05), Vec3::new(0.09, 0.09, 2.1));
        p.beam(Mat::Timber, a * at(s * 1.35, 0.75, 1.25), Vec3::new(0.09, 0.09, 2.5));
    }
    p.cube(cloth, a * at(0.0, 0.0, 2.33) * Mat4::from_rotation_x(0.25), Vec3::new(3.0, 1.95, 0.02));
    p.cube(cloth, a * at(0.0, -0.95, 1.98), Vec3::new(3.0, 0.02, 0.26));
    p.wall(Mat::Planks, a * at(0.0, -0.35, 0.86), Vec3::new(2.7, 0.95, 0.06));
    for s in [-1.0f32, 1.0] {
        p.beam(Mat::Timber, a * at(s * 1.05, -0.35, 0.42), Vec3::new(0.09, 0.8, 0.84));
    }
    for i in 0..9 {
        let j = rand2(i, goods, 48);
        let f = a * at(-1.1 + (i % 5) as f32 * 0.52 + j * 0.1, -0.6 + (i / 5) as f32 * 0.42, 0.89);
        match goods % 4 {
            0 => p.tube(Mat::Hay, f, 0.13, 0.08, 0.1, 9, true),
            1 => p.cube([Mat::Red, Mat::Blue, Mat::Linen, Mat::Sacking][i as usize % 4], f * at(0.0, 0.0, 0.07) * Mat4::from_rotation_z(j * 0.3), Vec3::new(0.4, 0.3, 0.14)),
            2 => {
                p.tube(Mat::Clay, f, 0.07, 0.12, 0.12, 10, false);
                p.tube(Mat::Clay, f * at(0.0, 0.0, 0.12), 0.12, 0.07, 0.12, 10, false);
            }
            _ => crate_box(p, f, 0.22),
        }
    }
}

/// A round timber or stone post cross in a churchyard, or a low headstone.
pub fn grave(p: &mut Parts, a: Mat4, wood: bool, seed: i32) {
    let j = rand2(seed, 1, 49);
    p.cube(Mat::Mud, a * at(0.0, 0.0, 0.04) * Mat4::from_rotation_x(0.02), Vec3::new(0.75, 1.9, 0.22));
    let f = a * at(0.0, 1.05, 0.0) * Mat4::from_rotation_x((j - 0.5) * 0.25) * Mat4::from_rotation_y((j * 7.0).sin() * 0.09);
    if wood {
        p.beam(Mat::Timber, f * at(0.0, 0.0, 0.45), Vec3::new(0.1, 0.07, 1.1));
        p.beam(Mat::Timber, f * at(0.0, -0.05, 0.7), Vec3::new(0.62, 0.06, 0.1));
    } else {
        p.wall(Mat::Ashlar, f * at(0.0, 0.0, 0.3), Vec3::new(0.62, 0.15, 0.75 + j * 0.2));
        p.cube(Mat::Ashlar, f * at(0.0, 0.0, 0.72 + j * 0.1), Vec3::new(0.42, 0.15, 0.18));
    }
}
