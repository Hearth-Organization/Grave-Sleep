//! What grows: autumn oaks, birches and bare dead trees (Hearth Engine's grown trees), the churchyard yew, bushes and
//! grass. Where each tree stands follows from the seed, so a wood is the same wood every time.

use crate::land::{Land, CHURCH, CRYPT, HALF};
use crate::noise::{fbm2, noise2, rand2, smoothstep};
use crate::places::{clear, Place};
use glam::{Mat4, Vec2, Vec3};
use hearth_game::trees::{CrownShape, GrownTree};
use hearth_render::{MeshData, Vertex};

/// 0 to 1: how thickly wooded a place is.
pub fn woods(p: Vec2) -> f32 {
    let n = fbm2(p.x / 190.0, p.y / 190.0, 3, 81);
    let crypt = 1.0 - smoothstep(25.0, 85.0, p.distance(CRYPT));
    smoothstep(0.02, 0.26, n + crypt * 0.6)
}

pub struct TreeKind {
    pub bark: MeshData,
    pub leaves: MeshData,
    /// The far stand-in: a few big leaf cards on a post.
    pub far: MeshData,
    pub leaf: [f32; 3],
}

/// The kinds of tree: oaks turning gold and russet, a yellow birch, a dead one, the yew.
pub fn kinds() -> Vec<TreeKind> {
    let mk = |seed, trunk, high, wide, shape, points, leaf_size, leaf: [f32; 3]| {
        let t = GrownTree { seed, trunk, crown_height: high, crown_radius: wide, shape, points, step: 0.36, reach: 2.6, leaf_size, lean: [0.4, -0.2], ..GrownTree::default() };
        let g = t.make();
        let (bark, mut leaves) = t.meshes(&g);
        // leaves lit as a rounded crown, not as flat cards every way
        let mid = Vec3::new(0.0, 0.0, trunk + high * 0.4);
        for v in &mut leaves.vertices {
            v.normal = ((Vec3::from(v.pos) - mid) / Vec3::new(wide, wide, high * 0.5) + Vec3::from(v.normal) * 0.35 + Vec3::Z * 0.25).normalize().to_array();
        }
        if points < 200 {
            leaves = MeshData::default();
        }
        let mut far = MeshData::default();
        for i in 0..34 {
            let r = |k| rand2(i, seed as i32 * 10 + k, 82) * 2.0 - 1.0;
            let mut d = Vec3::new(r(0), r(1), r(2));
            if d.length() > 1.0 {
                d = d.normalize();
            }
            let c = mid + Vec3::new(0.0, 0.0, high * 0.08) + d * Vec3::new(wide * 0.72, wide * 0.72, high * 0.36);
            card(&mut far, c, Vec3::new(r(3), r(4), 0.25).normalize(), wide * 0.62, (d + Vec3::Z * 0.4).normalize_or(Vec3::Z), i);
        }
        TreeKind { bark, leaves, far, leaf }
    };
    vec![
        mk(3, 2.6, 8.6, 4.8, CrownShape::Round, 2100, 0.74, [0.40, 0.29, 0.055]),
        mk(8, 3.1, 9.6, 5.2, CrownShape::Round, 2300, 0.74, [0.42, 0.17, 0.035]),
        mk(15, 2.2, 7.4, 4.2, CrownShape::Round, 1900, 0.7, [0.20, 0.21, 0.045]),
        mk(21, 3.4, 9.0, 2.5, CrownShape::Column, 1400, 0.6, [0.55, 0.40, 0.07]),
        mk(33, 3.0, 7.5, 3.6, CrownShape::Round, 180, 0.5, [0.3, 0.2, 0.1]),
        mk(40, 1.4, 8.0, 5.4, CrownShape::Round, 2600, 0.7, [0.035, 0.065, 0.03]),
    ]
}
/// The dead tree's and the yew's places in `kinds`.
pub const DEAD: usize = 4;
pub const YEW: usize = 5;

fn card(m: &mut MeshData, c: Vec3, n: Vec3, s: f32, lit: Vec3, turn: i32) {
    let u = n.any_orthonormal_vector();
    let (sn, cs) = (turn as f32 * 1.7).sin_cos();
    let (u, v) = (u * cs + n.cross(u) * sn, n.cross(u) * cs - u * sn);
    let first = m.vertices.len() as u32;
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.vertices.push(Vertex { pos: (c + (u * a + v * b) * s).to_array(), normal: lit.to_array(), uv: [a * 0.5 + 0.5, b * 0.5 + 0.5] });
    }
    m.indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
}

/// Every tree in the barony: its kind and place.
pub fn trees(land: &Land, places: &[&Place]) -> Vec<(usize, Mat4)> {
    let mut out = Vec::new();
    let step = 7.6;
    let n = (HALF * 2.0 / step) as i32;
    for j in 0..n {
        for i in 0..n {
            let q = Vec2::new(-HALF + (i as f32 + rand2(i, j, 83)) * step, -HALF + (j as f32 + rand2(i, j, 84)) * step);
            let dense = woods(q) * 0.86 + 0.012;
            if rand2(i, j, 85) > dense || !land.is_wild(q.x, q.y, 1.0) || !clear(places, q) {
                continue;
            }
            let h = land.height(q.x, q.y);
            // no trees on crags or above the tree line
            if h > 300.0 + noise2(q.x / 90.0, q.y / 90.0, 86) * 50.0 || land.normal(q.x, q.y).z < 0.75 {
                continue;
            }
            let k = match (rand2(i, j, 87) * 100.0) as i32 {
                0..=33 => 0,
                34..=58 => 1,
                59..=80 => 2,
                81..=95 => 3,
                _ => DEAD,
            };
            let s = 0.72 + rand2(i, j, 88) * 0.62;
            out.push((k, Mat4::from_translation(Vec3::new(q.x, q.y, h - 0.15)) * Mat4::from_rotation_z(rand2(i, j, 89) * 6.28) * Mat4::from_scale(Vec3::new(s, s, s * (0.9 + rand2(i, j, 90) * 0.2)))));
        }
    }
    let y = CHURCH + Vec2::new(15.0, -15.5);
    out.push((YEW, Mat4::from_translation(Vec3::new(y.x, y.y, land.height(y.x, y.y) - 0.1))));
    out
}

/// A tuft of grass: blades bending outward.
pub fn tuft() -> MeshData {
    let mut m = MeshData::default();
    for b in 0..16 {
        let r = |k| rand2(b, k, 95);
        let g = r(0) * std::f32::consts::TAU;
        let foot = Vec3::new((r(1) - 0.5) * 0.5, (r(2) - 0.5) * 0.5, -0.02);
        let (h, w) = (0.13 + r(3) * 0.24, 0.004 + r(4) * 0.004);
        let side = Vec3::new(g.cos(), g.sin(), 0.0);
        let lean = Vec3::new(-g.sin(), g.cos(), 0.0) * h * (0.25 + r(5) * 0.6);
        let first = m.vertices.len() as u32;
        for i in 0..=3 {
            let t = i as f32 / 3.0;
            let c = foot + Vec3::Z * h * (t - t * t * 0.18) + lean * t * t;
            let ww = side * w * (1.0 - t * 0.92);
            for (s, u) in [(-1.0, 0.0), (1.0, 1.0)] {
                m.vertices.push(Vertex { pos: (c + ww * s).to_array(), normal: (Vec3::Z + side * s * 0.25).normalize().to_array(), uv: [u, 1.0 - t] });
            }
        }
        for i in 0..3 {
            let a = first + i * 2;
            m.indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }
    }
    m
}

/// The tufts round a point, thinning outward to `reach`.
pub fn grass(land: &Land, places: &[&Place], eye: Vec2, reach: f32) -> Vec<Mat4> {
    let mut out = Vec::new();
    let step = 0.21;
    let n = (reach / step) as i32;
    let (ci, cj) = ((eye.x / step) as i32, (eye.y / step) as i32);
    for j in cj - n..cj + n {
        for i in ci - n..ci + n {
            let q = Vec2::new((i as f32 + rand2(i, j, 96)) * step, (j as f32 + rand2(i, j, 97)) * step);
            let d = q.distance(eye) / reach;
            if d > 1.0 || rand2(i, j, 98) < d * 0.9 {
                continue;
            }
            let thin = land.dirt(q.x, q.y).max(land.field(q.x, q.y)).max(woods(q) * 0.75);
            if thin + noise2(q.x / 1.6, q.y / 1.6, 99) * 0.3 > 0.42 || !clear(places, q) {
                continue;
            }
            let h = land.height(q.x, q.y);
            if land.water_level(q.x, q.y).is_some_and(|w| h < w + 0.15) || land.rock(q.x, q.y) > 0.4 {
                continue;
            }
            let s = 0.75 + rand2(i, j, 100) * 0.7 + noise2(q.x / 6.0, q.y / 6.0, 101) * 0.4;
            out.push(Mat4::from_translation(Vec3::new(q.x, q.y, h)) * Mat4::from_rotation_z(rand2(i, j, 102) * 6.28) * Mat4::from_scale(Vec3::splat(s)));
        }
    }
    out
}

/// A sprig of oak leaves on a clear ground (white where there's leaf, for the material to colour).
pub fn leaf_picture(n: usize) -> Vec<u8> {
    let mut px = vec![0u8; n * n * 4];
    let leaves: Vec<(Vec2, f32, f32, f32)> = (0..46).map(|i| {
        let r = |k| rand2(i, k, 103);
        let g = r(0) * std::f32::consts::TAU;
        (Vec2::from_angle(g) * r(1).sqrt() * 0.38 + 0.5, r(2) * 6.28, 0.062 + r(3) * 0.03, 0.62 + r(4) * 0.38)
    }).collect();
    for (c, turn, len, shade) in leaves {
        for j in 0..n {
            for i in 0..n {
                let q = (Vec2::new((i as f32 + 0.5) / n as f32, (j as f32 + 0.5) / n as f32) - c).rotate(Vec2::from_angle(-turn)) / len;
                if q.x.abs() > 1.0 {
                    continue;
                }
                // lobed edges, a pale midrib
                let w = 0.46 * (1.0 - q.x * q.x).sqrt() * (0.8 + 0.2 * (q.x * 13.0).cos());
                if q.y.abs() < w {
                    let v = shade * if q.y.abs() < 0.04 { 1.12 } else { 1.0 - q.y.abs() * 0.25 };
                    let k = (j * n + i) * 4;
                    let b = (v.min(1.0) * 255.0) as u8;
                    px[k..k + 4].copy_from_slice(&[b, b, b, 255]);
                }
            }
        }
    }
    // the clear parts keep the leaves' colour, so edges don't go dark when the picture is shrunk
    for k in px.as_chunks_mut::<4>().0 {
        if k[3] == 0 {
            k[..3].fill(200);
        }
    }
    px
}
