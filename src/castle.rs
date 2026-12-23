//! Castle Ashford: the curtain wall with its walk and battlements, four round towers, the gatehouse, the keep, and
//! the ward's buildings and work. In the castle's own space: X east, Y north, the bailey's ground at 0; the gate faces
//! east. Placed by `land::CASTLE`.

use crate::houses::*;
use crate::land::CASTLE_HALF as H;
use crate::mesh::{at, Mat, Parts};
use crate::walls::{battlements, panel, round_battlements, Hole};
use glam::{Mat4, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The curtain wall's height to its walk, and how thick it is (m).
pub const WALL: f32 = 10.0;
pub const THICK: f32 = 3.0;
pub const KEEP: f32 = 17.0;

/// Where a flag flies: the pole's foot, its height, the flag's size.
pub struct Flag {
    pub at: Vec3,
    pub pole: f32,
    pub size: [f32; 2],
}

pub struct Castle {
    pub parts: Parts,
    pub flags: Vec<Flag>,
    /// Fires (place, how big): lamps, flames and smoke go here.
    pub fires: Vec<(Vec3, f32)>,
}

pub fn build() -> Castle {
    let mut p = Parts::default();
    let mut flags = Vec::new();
    let mut fires = Vec::new();
    let turn = Mat4::from_rotation_z;

    // the curtain: four sides, each looking out; the east one is split by the gatehouse
    for (i, g) in [0.0, FRAC_PI_2, PI, -FRAC_PI_2].into_iter().enumerate() {
        let f = turn(g) * at(0.0, -H, 0.0);
        let runs: &[(f32, f32)] = if i == 1 { &[(-17.5, 24.0), (17.5, 24.0)] } else { &[(0.0, 58.0)] };
        for &(x, w) in runs {
            let slits: Vec<Hole> = (0..(w / 8.0) as i32).map(|k| Hole::slit(-w * 0.5 + 6.0 + k as f32 * 8.0, 4.2)).collect();
            panel(&mut p, Mat::Stone, Mat::Ashlar, f * at(x, 0.0, 0.0), w, WALL, THICK, &slits);
            for o in &slits {
                p.cube(Mat::Dark, f * at(x + o.x, 0.0, o.z + 0.75), Vec3::new(0.4, 0.05, 1.7));
            }
            // the foot sloped out against rams and miners
            p.cube(Mat::Rubble, f * at(x, -THICK * 0.5 - 0.05, 0.3) * Mat4::from_rotation_x(-0.28), Vec3::new(w, 0.9, 4.4));
            p.wall(Mat::Rubble, f * at(x, 0.0, -1.5), Vec3::new(w, THICK + 1.6, 3.0));
            battlements(&mut p, f * at(x, -THICK * 0.5, WALL), w);
            // flagstones along the walk
            p.cube(Mat::Flags, f * at(x, 0.3, WALL + 0.02), Vec3::new(w, THICK - 0.6, 0.06));
            // wooden hoardings hung out over part of the wall, as when trouble's expected
            if i == 2 || (i == 0 && x == 0.0) {
                hoarding(&mut p, f * at(if i == 2 { -9.0 } else { 12.0 }, -THICK * 0.5, WALL), 11.0);
            }
        }
    }
    // the corner towers
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let r = 5.2;
        let h = 15.5;
        let f = at(sx * H, sy * H, 0.0);
        tower(&mut p, f, r, h);
        let cone = f * at(0.0, 0.0, h + 0.4);
        p.tube(Mat::Slate, cone, r - 0.75, 0.05, 6.4, 24, false);
        p.tube(Mat::Stone, f * at(0.0, 0.0, h - 0.2), r - 1.1, r - 1.1, 0.8, 20, false);
        flags.push(Flag { at: Vec3::new(sx * H, sy * H, h + 6.4), pole: 3.4, size: [2.3, 1.5] });
    }

    gatehouse(&mut p, at(H, 0.0, 0.0) * turn(FRAC_PI_2));
    for s in [-1.0, 1.0] {
        flags.push(Flag { at: Vec3::new(H + 1.6, s * 5.3, 14.6), pole: 4.0, size: [1.9, 1.3] });
    }
    keep(&mut p, at(-18.0, 0.0, 0.0));
    flags.push(Flag { at: Vec3::new(-18.0, 0.0, KEEP + 0.3), pole: 9.0, size: [4.4, 2.8] });

    // the chapel of St Edmund against the north curtain, its bell-cote on the west gable
    let ch = at(-20.5, 25.6, 0.0);
    stone(&mut p, ch, 11.5, 7.2, 5.6, Mat::Slate, 3.2, 4);
    let cote = ch * at(-5.5, 0.0, 9.6);
    for s in [-1.0f32, 1.0] {
        p.cube(Mat::Ashlar, cote * at(0.0, s * 0.62, 0.9), Vec3::new(0.7, 0.34, 1.8));
    }
    p.cube(Mat::Ashlar, cote * at(0.0, 0.0, -0.1), Vec3::new(0.8, 1.7, 0.5));
    p.roof(Mat::Ashlar, cote * at(0.0, 0.0, 1.8), 0.85, 1.75, 0.8, 0.08, 0.0);
    p.tube(Mat::Iron, cote * at(0.0, 0.0, 0.65), 0.3, 0.12, 0.45, 12, true);
    for i in 0..3 {
        grave(&mut p, at(-26.0 + i as f32 * 2.0, 18.4, 0.0) * turn(PI), false, i);
    }

    // the kitchen and bakehouse, with the chimney that smokes all day
    let kit = at(-6.6, 26.2, 0.0);
    stone(&mut p, kit, 9.5, 7.0, 4.4, Mat::Shingle, -1.0, 3);
    p.tube(Mat::Rubble, kit * at(3.0, 1.0, 4.0), 1.1, 0.75, 7.6, 12, false);
    p.tube(Mat::Dark, kit * at(3.0, 1.0, 11.5), 0.72, 0.7, 0.05, 12, true);
    fires.push((Vec3::new(-3.6, 27.2, 11.6), -1.0));
    for (x, y) in [(-2.4, 21.8), (-1.7, 22.3), (-2.0, 21.2)] {
        barrel(&mut p, at(x, y, 0.0));
    }
    firewood(&mut p, at(-10.0, 21.7, 0.0), 2.6);

    // the smithy: forge, anvil on its stump, quench tub
    let sm = at(4.6, 27.9, 0.0);
    lean_to(&mut p, sm, 8.4, 5.2, 4.4, 2.9, Mat::Shingle);
    p.wall(Mat::Rubble, sm * at(-2.2, 1.1, 0.42), Vec3::new(1.9, 1.5, 0.84));
    p.cube(Mat::Rubble, sm * at(-2.2, 1.8, 2.6), Vec3::new(1.4, 0.8, 4.2));
    p.cube(Mat::Ember, sm * at(-2.2, 0.9, 0.86), Vec3::new(0.8, 0.6, 0.08));
    fires.push((Vec3::new(2.4, 28.7, 1.2), 0.8));
    p.tube(Mat::Bark, sm * at(0.6, -0.6, 0.0), 0.34, 0.31, 0.5, 11, true);
    p.wall(Mat::Iron, sm * at(0.6, -0.6, 0.6), Vec3::new(0.3, 0.2, 0.2));
    p.cube(Mat::Iron, sm * at(0.66, -0.6, 0.74), Vec3::new(0.62, 0.17, 0.1));
    p.tube(Mat::Iron, sm * at(0.35, -0.6, 0.74) * Mat4::from_rotation_y(-FRAC_PI_2), 0.05, 0.01, 0.28, 8, false);
    barrel(&mut p, sm * at(2.0, 0.3, -0.35));
    for i in 0..6 {
        p.tube(Mat::Iron, sm * at(3.2, 1.9 - i as f32 * 0.22, 0.02) * Mat4::from_rotation_x(0.1), 0.018, 0.018, 1.9, 6, true);
    }

    // stone steps up to the wall-walk along the north curtain
    let n = 40;
    for i in 0..n {
        let h = WALL * (i + 1) as f32 / n as f32;
        p.wall(Mat::Ashlar, at(9.6 + i as f32 * 0.38, 29.6, h * 0.5), Vec3::new(0.4, 1.8, h));
    }

    // the barracks: a long jettied range on the south curtain
    let house = |w, d, storeys, roof, chimney, seed| House { w, d, storeys, roof, chimney, seed };
    timber(&mut p, at(-15.5, -25.6, 0.0) * turn(PI), &house(16.0, 6.2, 2, Mat::Shingle, true, 5));
    // the stables, open-fronted, straw on the floor
    lean_to(&mut p, at(4.5, -27.6, 0.0) * turn(PI), 14.0, 5.4, 4.2, 2.8, Mat::Thatch);
    p.cube(Mat::Hay, at(4.5, -27.8, 0.03), Vec3::new(13.4, 4.8, 0.08));
    for i in 0..3 {
        p.wall(Mat::Planks, at(0.8 + i as f32 * 3.6, -28.4, 0.75), Vec3::new(0.08, 3.4, 1.5));
    }
    // the storehouse
    timber(&mut p, at(20.0, -25.8, 0.0) * turn(PI), &house(7.6, 5.6, 1, Mat::Shingle, false, 9));
    for i in 0..7 {
        sack(&mut p, at(15.2 + (i % 4) as f32 * 0.55, -22.0 - (i / 4) as f32 * 0.6, 0.0));
    }
    // the armoury and guardroom by the gate
    lean_to(&mut p, at(27.8, -16.5, 0.0) * turn(-FRAC_PI_2), 9.0, 4.6, 4.4, 2.9, Mat::Shingle);
    for i in 0..5 {
        let m = [Mat::Red, Mat::Gold, Mat::Blue, Mat::Red, Mat::Linen][i];
        p.tube(m, at(30.2, -20.0 + i as f32 * 1.25, 1.5) * Mat4::from_rotation_y(-FRAC_PI_2), 0.4, 0.4, 0.05, 16, true);
        p.tube(Mat::Iron, at(30.15, -20.0 + i as f32 * 1.25, 1.5) * Mat4::from_rotation_y(-FRAC_PI_2), 0.1, 0.05, 0.1, 10, true);
    }
    for i in 0..3 {
        crate_box(&mut p, at(27.6, -13.6 + i as f32 * 0.9, 0.0), 0.7);
    }

    // the yard's own things
    well(&mut p, at(6.0, -9.0, 0.0));
    cart(&mut p, at(15.0, -16.0, 0.0) * turn(0.5), true);
    cart(&mut p, at(24.6, 12.5, 0.0) * turn(1.9), false);
    haystack(&mut p, at(27.0, 9.4, 0.0), 1.35);
    firewood(&mut p, at(-5.4, -27.6, 0.0) * turn(PI), 3.2);
    p.tube(Mat::Bark, at(-5.6, -23.6, 0.0), 0.36, 0.33, 0.5, 11, true);
    // the tiltyard: pells to hack at
    for i in 0..3 {
        let f = at(12.0 + i as f32 * 3.0, -5.5, 0.0);
        p.tube(Mat::Bark, f, 0.17, 0.14, 1.9, 9, true);
        p.beam(Mat::Timber, f * at(0.0, 0.0, 1.35), Vec3::new(0.1, 1.1, 0.12));
    }
    // braziers either side of the hall door
    for y in [-6.2f32, 0.6] {
        let f = at(-5.6, y, 0.0);
        for k in 0..3 {
            let g = k as f32 / 3.0 * TAU;
            p.beam(Mat::Iron, f * turn(g) * at(0.2, 0.0, 0.45) * Mat4::from_rotation_y(-0.2), Vec3::new(0.035, 0.035, 0.95));
        }
        p.tube(Mat::Iron, f * at(0.0, 0.0, 0.78), 0.18, 0.32, 0.26, 12, false);
        p.tube(Mat::Ember, f * at(0.0, 0.0, 0.8), 0.24, 0.26, 0.14, 12, true);
        fires.push((Vec3::new(-5.6, y, 1.1), 1.0));
    }
    // a flagged way from the gate to the hall door
    p.cube(Mat::Flags, at(12.0, -1.4, 0.0) * turn(-0.05), Vec3::new(41.0, 3.0, 0.07));
    Castle { parts: p, flags, fires }
}

/// A round tower with a battered foot, string courses, slits all round and battlements.
fn tower(p: &mut Parts, f: Mat4, r: f32, h: f32) {
    p.tube(Mat::Rubble, f * at(0.0, 0.0, -3.0), r + 1.5, r + 0.02, 5.6, 32, false);
    p.tube(Mat::Stone, f, r, r - 0.12, h, 32, true);
    p.solids.push((f * at(0.0, 0.0, h * 0.5), Vec3::new(r * 0.8, r * 0.8, h * 0.5)));
    for z in [h * 0.38, h * 0.7, h - 0.2] {
        p.tube(Mat::Ashlar, f * at(0.0, 0.0, z), r + 0.02, r + 0.16, 0.12, 32, false);
        p.tube(Mat::Ashlar, f * at(0.0, 0.0, z + 0.12), r + 0.16, r - 0.02, 0.16, 32, false);
    }
    for (k, z) in [(0, 3.4), (1, 7.2), (2, 11.8)] {
        for i in 0..6 {
            let g = (i as f32 + k as f32 * 0.5) / 6.0 * TAU;
            slit(p, f * Mat4::from_rotation_z(g) * at(0.0, -r + 0.03, z));
        }
    }
    round_battlements(p, f * at(0.0, 0.0, h), r + 0.12);
}

/// An arrow slit in its dressed stones (a dark gap: for walls you don't see through).
fn slit(p: &mut Parts, f: Mat4) {
    p.cube(Mat::Ashlar, f, Vec3::new(0.62, 0.12, 1.75));
    p.cube(Mat::Dark, f * at(0.0, -0.03, 0.0), Vec3::new(0.13, 0.1, 1.3));
    p.cube(Mat::Dark, f * at(0.0, -0.03, 0.15), Vec3::new(0.42, 0.1, 0.13));
}

/// Two round towers with the gate between them (its front -Y): a pointed arch, the portcullis up in its slot, the
/// doors folded back, the chamber over it, machicolations.
fn gatehouse(p: &mut Parts, f: Mat4) {
    let h = 13.2;
    for s in [-1.0f32, 1.0] {
        tower(p, f * at(s * 5.3, -1.2, 0.0), 2.9, h);
    }
    panel(p, Mat::Stone, Mat::Ashlar, f * at(0.0, -1.6, 0.0), 7.6, h - 1.0, 1.4, &[Hole::arch(0.0, 0.0, 3.7, 2.9), Hole::arch(-1.1, 8.4, 0.7, 1.1), Hole::arch(1.1, 8.4, 0.7, 1.1)]);
    panel(p, Mat::Stone, Mat::Ashlar, f * at(0.0, 3.4, 0.0) * Mat4::from_rotation_z(PI), 13.0, h - 1.0, 1.2, &[Hole::arch(0.0, 0.0, 3.7, 2.9), Hole::arch(-3.6, 7.6, 0.9, 1.3), Hole::arch(3.6, 7.6, 0.9, 1.3)]);
    // the passage's sides and roof
    for s in [-1.0f32, 1.0] {
        p.wall(Mat::Stone, f * at(s * 2.6, 1.0, 3.2), Vec3::new(1.4, 4.2, 6.4));
        p.wall(Mat::Stone, f * at(s * 6.1, 1.3, (h - 1.0) * 0.5), Vec3::new(0.9, 4.2, h - 1.0));
        // the doors, folded back
        p.cube(Mat::Door, f * at(s * 1.78, 0.6, 1.9), Vec3::new(0.12, 1.8, 3.8));
    }
    p.cube(Mat::Timber, f * at(0.0, 1.0, 6.5), Vec3::new(5.0, 4.4, 0.3));
    p.cube(Mat::Flags, f * at(0.0, 0.9, h - 0.95), Vec3::new(12.6, 5.0, 0.2));
    // the portcullis, its points showing below the arch
    for i in 0..9 {
        let x = -1.7 + i as f32 * 0.425;
        p.cube(Mat::Iron, f * at(x, -0.7, 5.6), Vec3::new(0.08, 0.08, 3.4));
        p.tube(Mat::Iron, f * at(x, -0.7, 3.9) * Mat4::from_rotation_x(PI), 0.05, 0.0, 0.25, 4, false);
    }
    for i in 0..7 {
        p.cube(Mat::Iron, f * at(0.0, -0.7, 4.15 + i as f32 * 0.45), Vec3::new(3.5, 0.06, 0.08));
    }
    // machicolations: a parapet out on corbels over the gate
    for i in 0..5 {
        let x = -2.0 + i as f32;
        p.cube(Mat::Ashlar, f * at(x, -2.75, 10.9), Vec3::new(0.34, 0.9, 0.5));
        p.cube(Mat::Ashlar, f * at(x, -2.55, 10.45), Vec3::new(0.34, 0.5, 0.45));
    }
    battlements(p, f * at(0.0, -3.1, 11.2), 5.4);
    battlements(p, f * at(0.0, 4.1, h - 0.95) * Mat4::from_rotation_z(PI), 12.6);
    // Aldric's arms over the arch: a gold chevron on red
    let sh = f * at(0.0, -2.36, 7.5);
    p.cube(Mat::Red, sh, Vec3::new(1.2, 0.1, 1.4));
    for s in [-1.0f32, 1.0] {
        p.cube(Mat::Gold, sh * at(s * 0.27, -0.06, 0.05) * Mat4::from_rotation_y(s * 0.7), Vec3::new(0.78, 0.04, 0.24));
    }
}

/// The keep: a square great tower with clasping corner turrets, buttresses, a forebuilding stair and real windows.
/// The hall's door faces east.
fn keep(p: &mut Parts, f: Mat4) {
    let (w, t) = (20.0, 2.2);
    for (i, g) in [0.0, FRAC_PI_2, PI, -FRAC_PI_2].into_iter().enumerate() {
        let a = f * Mat4::from_rotation_z(g) * at(0.0, -w * 0.5 + t * 0.5, 0.0);
        let mut holes = vec![Hole::arch(-5.0, 8.2, 1.1, 1.7), Hole::arch(0.0, 8.2, 1.1, 1.7), Hole::arch(5.0, 8.2, 1.1, 1.7), Hole::slit(-3.0, 13.0), Hole::slit(3.0, 13.0)];
        if i == 1 {
            holes.push(Hole::arch(-3.5, 0.0, 1.9, 2.3));
            holes.push(Hole::slit(4.0, 3.0));
        } else {
            holes.extend([Hole::slit(-4.0, 3.0), Hole::slit(4.0, 3.0)]);
        }
        let span = if i % 2 == 0 { w } else { w - t * 2.0 };
        panel(p, Mat::Stone, Mat::Ashlar, a, span, KEEP, t, &holes);
        for o in holes.iter().filter(|o| o.z > 0.0) {
            p.cube(Mat::Dark, a * at(o.x, 0.35, o.z + o.h * 0.5 + 0.3), Vec3::new(o.w + 0.1, 0.05, o.h + 1.4));
        }
        let out = f * Mat4::from_rotation_z(g) * at(0.0, -w * 0.5, 0.0);
        for x in [-7.2f32, 7.2] {
            p.wall(Mat::Ashlar, out * at(x, -0.25, KEEP * 0.42), Vec3::new(1.2, 0.5, KEEP * 0.84));
        }
        p.cube(Mat::Rubble, out * at(0.0, -0.1, 0.2) * Mat4::from_rotation_x(-0.3), Vec3::new(w + 0.8, 0.7, 2.6));
        p.cube(Mat::Ashlar, out * at(0.0, -0.05, 7.2), Vec3::new(w + 0.1, 0.24, 0.26));
        battlements(p, out * at(0.0, 0.0, KEEP), w);
    }
    // floors, and the lead-grey roof deck
    p.wall(Mat::Flags, f * at(0.0, 0.0, 0.02), Vec3::new(w - 0.5, w - 0.5, 0.14));
    p.wall(Mat::Planks, f * at(0.0, 0.0, 7.0), Vec3::new(w - t * 2.0, w - t * 2.0, 0.3));
    p.wall(Mat::Slate, f * at(0.0, 0.0, KEEP - 0.1), Vec3::new(w - 0.5, w - 0.5, 0.25));
    for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let c = f * at(sx * (w * 0.5 - 0.6), sy * (w * 0.5 - 0.6), 0.0);
        p.wall(Mat::Ashlar, c * at(0.0, 0.0, 10.2), Vec3::new(2.9, 2.9, 20.4));
        for g in [0.0, FRAC_PI_2, PI, -FRAC_PI_2] {
            battlements(p, c * Mat4::from_rotation_z(g) * at(0.0, -1.45, 20.4), 2.9);
        }
    }
    // the hall door's oak, one leaf open
    p.cube(Mat::Door, f * at(w * 0.5 - 1.2, -4.25, 1.5) * Mat4::from_rotation_z(1.1), Vec3::new(0.1, 0.95, 3.0));
}

/// A timber gallery hung out from the battlements, its floor open over the wall's foot.
fn hoarding(p: &mut Parts, f: Mat4, w: f32) {
    let n = (w / 1.8) as i32;
    for i in 0..=n {
        let x = -w * 0.5 + w * i as f32 / n as f32;
        p.beam(Mat::Timber, f * at(x, -0.5, 0.0), Vec3::new(0.18, 2.6, 0.2));
        p.beam(Mat::Timber, f * at(x, -0.75, -0.75) * Mat4::from_rotation_x(-0.75), Vec3::new(0.14, 0.14, 2.0));
        p.beam(Mat::Timber, f * at(x, -1.65, 1.1), Vec3::new(0.16, 0.16, 2.2));
    }
    for (z, h) in [(0.55, 0.9), (1.85, 0.7)] {
        p.cube(Mat::Planks, f * at(0.0, -1.75, z), Vec3::new(w + 0.2, 0.06, h));
    }
    p.cube(Mat::Planks, f * at(0.0, -1.1, 0.12), Vec3::new(w, 1.2, 0.05));
    p.cube(Mat::Shingle, f * at(0.0, -0.75, 2.75) * Mat4::from_rotation_x(0.5), Vec3::new(w + 0.6, 3.1, 0.08));
    for s in [-1.0f32, 1.0] {
        p.cube(Mat::Planks, f * at(s * w * 0.5, -0.95, 1.1), Vec3::new(0.05, 1.6, 2.1));
    }
}
