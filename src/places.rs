//! Ashford town, Millbrook and the hamlets, laid out on the land.

use crate::houses::*;
use crate::land::{closest_on, Land, CASTLE, CHURCH, CRYPT, FIELDS, THORNBY, TOWN_LINE, VILLAGE, WATCHTOWER, WENDFORD};
use crate::mesh::{at, facing, placed, Mat, Parts};
use crate::noise::rand2;
use crate::walls::{panel, round_battlements, Hole};
use glam::{Mat4, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Default)]
pub struct Place {
    pub parts: Parts,
    /// Chimneys' tops (smoke), in the world.
    pub smoke: Vec<Vec3>,
    /// What trees and grass keep out of: middle and radius.
    pub keep_out: Vec<(Vec2, f32)>,
}

impl Place {
    /// A house at a place, its front along `front`, standing on the lowest of its corners.
    fn house(&mut self, land: &Land, c: Vec2, front: Vec2, h: House) {
        let g = facing(front);
        let mut z = f32::MAX;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let q = c + Vec2::new(x * h.w * 0.5, y * h.d * 0.5).rotate(Vec2::from_angle(g));
            z = z.min(land.height(q.x, q.y));
        }
        let a = placed(c.extend(z + 0.12), g);
        timber(&mut self.parts, a, &h);
        if h.chimney {
            self.smoke.push(a.transform_point3(Vec3::new(0.0, h.d * 0.16, 0.45 + h.storeys as f32 * 2.45 + h.d * 0.62 + 1.9)));
        }
        self.keep_out.push((c, h.w.max(h.d) * 0.62 + 0.8));
    }
    fn on(&mut self, land: &Land, c: Vec2, turn: f32) -> Mat4 {
        placed(c.extend(land.height(c.x, c.y)), turn)
    }
}

/// A point `s` metres down Ashford's high street, and the way the street runs there.
pub fn street(s: f32) -> (Vec2, Vec2) {
    let mut s = s;
    for (i, w) in TOWN_LINE.windows(2).enumerate() {
        let l = w[0].distance(w[1]);
        if s <= l || i == TOWN_LINE.len() - 2 {
            return (w[0].lerp(w[1], s / l), (w[1] - w[0]) / l);
        }
        s -= l;
    }
    unreachable!()
}

/// Ashford: terraced, jettied houses down both sides of the street, the tavern, and at the bend the market square with
/// its stalls, cross and well; cottages on a lane behind.
pub fn ashford(land: &Land) -> Place {
    let mut t = Place::default();
    let len = TOWN_LINE.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
    let square = TOWN_LINE[0].distance(TOWN_LINE[1]);
    let mut seed = 100;
    for side in [1.0f32, -1.0] {
        for (from, to) in [(2.0, square - 11.0), (square + 11.0, len + 6.0)] {
            let mut s = from;
            while s < to - 4.0 {
                seed += 1;
                let r = |k| rand2(seed, k, 60);
                let tavern = side > 0.0 && from > square && s == from;
                let w = if tavern { 11.5 } else { 5.6 + r(0) * 2.6 };
                let (c, u) = street(s + w * 0.5);
                let out = Vec2::new(-u.y, u.x) * side;
                let d = if tavern { 7.4 } else { 5.6 + r(1) * 1.2 };
                let storeys = if tavern { 3 } else if r(2) < 0.7 { 2 } else { 1 };
                let roof = if tavern { Mat::Slate } else { [Mat::Thatch, Mat::Thatch, Mat::Shingle, Mat::Thatch, Mat::Slate][(r(3) * 4.99) as usize] };
                let back = 7.2 + d * 0.5 + r(4) * 0.8;
                t.house(land, c + out * back, -out, House { w, d, storeys, roof, chimney: tavern || r(5) < 0.6, seed });
                let step = t.on(land, c + out * (back - d * 0.5 - 1.1) + u * w * 0.36, facing(-out));
                match (r(6) * 6.0) as i32 {
                    0 => barrel(&mut t.parts, step),
                    1 => crate_box(&mut t.parts, step, 0.6),
                    2 => firewood(&mut t.parts, step, 1.5),
                    _ => {}
                }
                if tavern {
                    let sign = t.on(land, c + out * (back - d * 0.5), facing(-out));
                    t.parts.beam(Mat::Timber, sign * at(-2.6, -1.1, 3.6), Vec3::new(0.09, 1.7, 0.09));
                    t.parts.cube(Mat::Red, sign * at(-2.6, -1.5, 3.05), Vec3::new(0.05, 0.75, 0.85));
                    t.parts.tube(Mat::Gold, sign * at(-2.66, -1.5, 3.05) * Mat4::from_rotation_y(-FRAC_PI_2) * at(0.0, 0.0, -0.06), 0.24, 0.24, 0.2, 14, true);
                    for k in 0..3 {
                        barrel(&mut t.parts, sign * at(-4.6 + k as f32 * 0.8, -1.0, 0.0));
                    }
                    t.parts.wall(Mat::Planks, sign * at(2.6, -2.0, 0.75), Vec3::new(2.2, 0.75, 0.07));
                    for y in [-1.3, -2.7] {
                        t.parts.wall(Mat::Planks, sign * at(2.6, y, 0.42), Vec3::new(2.2, 0.3, 0.06));
                    }
                }
                s += w + 0.3 + r(7) * 1.1;
            }
        }
    }
    let (c, u) = street(square);
    let v = Vec2::new(-u.y, u.x);
    for (k, (a, b, w)) in [(-6.0, 16.5, 8.0), (3.0, 17.5, 7.5), (-3.0, -16.5, 8.5), (6.5, -16.0, 7.0)].into_iter().enumerate() {
        t.house(land, c + u * a + v * b, -v * f32::signum(b), House { w, d: 6.2, storeys: 2 + (k == 1) as u32, roof: if k % 2 == 0 { Mat::Thatch } else { Mat::Slate }, chimney: true, seed: 200 + k as i32 });
    }
    for k in 0..5 {
        let (c, u) = street(square + 14.0 + k as f32 * 8.6);
        let out = Vec2::new(-u.y, u.x) * -1.0;
        t.house(land, c + out * 25.0, out, House { w: 6.4, d: 5.0, storeys: 1, roof: Mat::Thatch, chimney: k % 2 == 0, seed: 220 + k });
    }
    for i in 0..8 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let (c, u) = street(square - 8.5 + (i / 2) as f32 * 5.6);
        let v = Vec2::new(-u.y, u.x) * side;
        let f = t.on(land, c + v * 6.4, facing(-v));
        stall(&mut t.parts, f, [Mat::Red, Mat::Linen, Mat::Blue, Mat::Sacking, Mat::Linen, Mat::Red, Mat::Gold, Mat::Blue][i], i as i32);
        t.keep_out.push((c + v * 6.4, 2.2));
        if i % 3 == 0 {
            crate_box(&mut t.parts, f * at(1.9, 0.4, 0.0), 0.6);
            barrel(&mut t.parts, f * at(-1.9, 0.5, 0.0));
        }
    }
    // the market cross on its steps, and the well
    let f = t.on(land, c - v * 11.0 + u * 1.5, facing(v));
    for i in 0..4 {
        t.parts.wall(Mat::Ashlar, f * at(0.0, 0.0, 0.05 + i as f32 * 0.25), Vec3::new(3.4 - i as f32 * 0.75, 3.4 - i as f32 * 0.75, 0.3));
    }
    t.parts.tube(Mat::Ashlar, f * at(0.0, 0.0, 0.9), 0.24, 0.16, 3.4, 8, true);
    t.parts.cube(Mat::Ashlar, f * at(0.0, 0.0, 4.6), Vec3::new(1.3, 0.24, 0.26));
    t.parts.cube(Mat::Ashlar, f * at(0.0, 0.0, 4.75), Vec3::new(0.26, 0.24, 1.3));
    let f = t.on(land, c + v * 11.2 - u * 1.0, 0.4);
    well(&mut t.parts, f);
    for (s, b, g, load) in [(9.0, 4.6, 0.1, true), (square + 15.0, -4.6, 3.0, false), (square + 38.0, 4.7, 0.0, true)] {
        let (c, u) = street(s);
        let f = t.on(land, c + Vec2::new(-u.y, u.x) * b, u.y.atan2(u.x) + g);
        cart(&mut t.parts, f, load);
    }
    t
}

/// Millbrook: cottages round the green, the church of St Oswin with its tower and yew, the graves, the crypt in the
/// woods, field walls and stooks.
pub fn millbrook(land: &Land) -> Place {
    let mut t = Place::default();
    let spots = [(-24.0, 12.0, 0.7), (-9.0, 23.0, 0.3), (9.0, 24.0, -0.2), (26.0, 14.0, -0.9), (31.0, -4.0, -1.5), (17.0, -22.0, 2.8), (-2.0, -26.0, 3.1), (-20.0, -18.0, 2.3), (-34.0, -4.0, 1.5), (-40.0, 20.0, 1.0), (4.0, 42.0, 0.0), (-20.0, 38.0, 0.4)];
    for (i, (x, y, _)) in spots.into_iter().enumerate() {
        let r = |k| rand2(i as i32, k, 61);
        let c = VILLAGE + Vec2::new(x, y);
        let front = (VILLAGE - c).normalize().rotate(Vec2::from_angle((r(3) - 0.5) * 0.5));
        t.house(land, c, front, House { w: 7.0 + r(0) * 2.4, d: 5.2 + r(1) * 0.8, storeys: 1 + (i % 5 == 1) as u32, roof: Mat::Thatch, chimney: r(2) < 0.6, seed: 300 + i as i32 });
        let f = t.on(land, c - front * 5.2 + Vec2::new(front.y, -front.x) * 2.0, r(4) * 3.0);
        match i % 4 {
            0 => haystack(&mut t.parts, f, 1.5),
            1 => firewood(&mut t.parts, f, 2.2),
            2 => barrel(&mut t.parts, f),
            _ => cart(&mut t.parts, f, false),
        }
    }
    let f = t.on(land, VILLAGE + Vec2::new(4.0, 3.0), 0.3);
    well(&mut t.parts, f);

    // the church: nave, chancel, a square west tower with battlements
    let z = land.height(CHURCH.x, CHURCH.y);
    let f = placed(CHURCH.extend(z), 0.12);
    let p = &mut t.parts;
    stone(p, f, 17.0, 8.4, 6.4, Mat::Slate, -4.4, 5);
    stone(p, f * at(11.6, 0.0, 0.0), 7.6, 6.0, 4.8, Mat::Slate, 1.6, 2);
    let tw = f * at(-11.2, 0.0, 0.0);
    for g in [0.0, FRAC_PI_2, PI, -FRAC_PI_2] {
        let a = tw * Mat4::from_rotation_z(g);
        panel(p, Mat::Stone, Mat::Ashlar, a * at(0.0, -2.35, 0.0), 5.6, 15.0, 0.9, &[Hole::arch(-0.75, 11.2, 0.85, 1.5), Hole::arch(0.75, 11.2, 0.85, 1.5), Hole::arch(0.0, 5.4, 0.6, 1.3)]);
        crate::walls::battlements(p, a * at(0.0, -2.85, 15.0), 5.7);
        for z in [4.6, 10.2] {
            p.cube(Mat::Ashlar, a * at(0.0, -2.82, z), Vec3::new(5.8, 0.24, 0.22));
        }
        for s in [-1.0f32, 1.0] {
            p.wall(Mat::Ashlar, a * at(s * 2.5, -3.1, 4.5), Vec3::new(0.75, 0.8, 9.0));
        }
    }
    p.cube(Mat::Dark, tw * at(0.0, 0.0, 5.0), Vec3::new(3.7, 3.7, 10.0));
    p.tube(Mat::Iron, tw * at(0.0, 0.0, 11.3), 0.75, 0.32, 1.1, 14, true);
    p.wall(Mat::Slate, tw * at(0.0, 0.0, 14.8), Vec3::new(5.0, 5.0, 0.3));
    t.keep_out.push((CHURCH, 15.0));
    // the churchyard: its graves in rows, the newest with wooden crosses, inside a rubble wall
    for i in 0..34 {
        let (row, k) = (i / 9, i % 9);
        let q = CHURCH + Vec2::new(-9.0 + k as f32 * 2.7 + rand2(i, 1, 62), -8.5 - row as f32 * 3.4 + rand2(i, 2, 62) * 0.6);
        let f = t.on(land, q, (rand2(i, 3, 62) - 0.5) * 0.25);
        grave(&mut t.parts, f, i > 21, i);
    }
    let mut ring = Vec::new();
    for (a, b) in [((-19.0, 9.0), (21.0, 9.0)), ((21.0, 9.0), (21.0, -23.0)), ((21.0, -23.0), (-19.0, -23.0)), ((-19.0, -23.0), (-19.0, -4.0)), ((-19.0, 2.0), (-19.0, 9.0))] {
        ring.push((CHURCH + Vec2::new(a.0, a.1), CHURCH + Vec2::new(b.0, b.1)));
    }
    for (a, b) in ring {
        dry_wall(&mut t.parts, land, a, b);
    }
    // stooks and walls about the fields
    for (n, (c, size, turn)) in FIELDS.into_iter().enumerate() {
        let r = Vec2::from_angle(turn);
        let corner = |x: f32, y: f32| c + Vec2::new(x * (size.x * 0.5 + 1.6), y * (size.y * 0.5 + 1.6)).rotate(r);
        dry_wall(&mut t.parts, land, corner(-1.0, 1.0), corner(1.0, 1.0));
        dry_wall(&mut t.parts, land, corner(1.0, 1.0), corner(1.0, -0.7));
        for i in 0..14 {
            let q = c + Vec2::new((rand2(i, n as i32, 63) - 0.5) * size.x * 0.85, (((i % 4) as f32 + 0.5) / 4.0 - 0.5) * size.y * 0.8).rotate(r);
            let f = t.on(land, q, i as f32);
            for k in 0..5 {
                let g = k as f32 / 5.0 * std::f32::consts::TAU;
                t.parts.tube(Mat::Hay, f * Mat4::from_rotation_z(g) * at(0.28, 0.0, 0.0) * Mat4::from_rotation_y(-0.24), 0.17, 0.07, 1.1, 7, true);
            }
        }
    }
    // the crypt: a low stone front let into a mound in the woods
    let to = (VILLAGE - CRYPT).normalize();
    let f = t.on(land, CRYPT, facing(to));
    let p = &mut t.parts;
    panel(p, Mat::Rubble, Mat::Ashlar, f * at(0.0, -1.6, -0.3), 5.4, 3.4, 0.7, &[Hole::arch(0.0, 0.0, 1.3, 1.4)]);
    p.gable(Mat::Rubble, f * at(0.0, -1.95, 3.1) * Mat4::from_rotation_z(-FRAC_PI_2), 0.0, 5.4, 1.3, 1.0);
    p.wall(Mat::Rubble, f * at(0.0, 1.0, 1.4), Vec3::new(5.0, 4.6, 3.2));
    p.arch(Mat::Dark, f * at(0.0, -1.3, -0.3), 1.3, 1.4);
    p.roof(Mat::Ashlar, f * at(0.0, 0.7, 3.0) * Mat4::from_rotation_z(FRAC_PI_2), 5.6, 5.8, 1.3, 0.16, 0.0);
    t.keep_out.push((CRYPT, 5.0));

    // the lone watchtower on its rise
    let f = t.on(land, WATCHTOWER, 0.0);
    t.parts.tube(Mat::Rubble, f * at(0.0, 0.0, -2.0), 4.6, 3.5, 4.0, 24, false);
    t.parts.tube(Mat::Stone, f, 3.5, 3.3, 13.0, 24, true);
    round_battlements(&mut t.parts, f * at(0.0, 0.0, 13.0), 3.5);
    t
}

/// A dry-stone wall between two points, following the ground.
fn dry_wall(p: &mut Parts, land: &Land, a: Vec2, b: Vec2) {
    let n = (a.distance(b) / 2.0).ceil() as i32;
    for i in 0..n {
        let (q, w) = (a.lerp(b, i as f32 / n as f32), a.lerp(b, (i + 1) as f32 / n as f32));
        let (za, zb) = (land.height(q.x, q.y), land.height(w.x, w.y));
        let m = (q + w) * 0.5;
        let d = w - q;
        let j = rand2(i, (a.x * 3.0) as i32, 64) * 0.14;
        let f = placed(m.extend((za + zb) * 0.5 + 0.3), d.y.atan2(d.x)) * Mat4::from_rotation_y(-((zb - za) / d.length()).atan());
        p.wall(Mat::Rubble, f, Vec3::new(d.length() + 0.05, 0.5 + j * 0.5, 1.4 + j));
    }
}

/// Thornby and Wendford.
pub fn hamlets(land: &Land) -> Place {
    let mut t = Place::default();
    for (n, c, count) in [(0, THORNBY, 8), (1, WENDFORD, 7)] {
        for i in 0..count {
            let g = i as f32 / count as f32 * std::f32::consts::TAU + n as f32;
            let q = c + Vec2::from_angle(g) * (17.0 + rand2(i, n, 65) * 15.0);
            t.house(land, q, (c - q).normalize(), House { w: 6.5 + rand2(i, n, 66) * 1.6, d: 5.1, storeys: 1, roof: Mat::Thatch, chimney: i % 2 == 0, seed: 400 + n * 20 + i });
        }
        let f = t.on(land, c, 0.0);
        well(&mut t.parts, f);
        let f = t.on(land, c + Vec2::new(6.0, -7.0), 0.0);
        haystack(&mut t.parts, f, 1.7);
    }
    t
}

/// Whether grass and trees may stand here as far as the buildings go.
pub fn clear(places: &[&Place], q: Vec2) -> bool {
    let c = q - CASTLE;
    if c.x.abs() < 39.0 && c.y.abs() < 39.0 {
        return false;
    }
    places.iter().all(|p| p.keep_out.iter().all(|(m, r)| m.distance_squared(q) > r * r)) && closest_on(q, &TOWN_LINE).1 > 5.0
}
