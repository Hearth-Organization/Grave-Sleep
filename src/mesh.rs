//! Building things out of real parts: boxes, beams, tubes, cones, arches and roofs, gathered by what they're made of.
//! Every face carries its picture by the metre (`Mat::repeat`), running the way the stuff would really be laid:
//! courses of stone level, thatch and slates down the slope, a beam's grain along the beam.

use glam::{Mat4, Vec2, Vec3};
use hearth_render::{MeshData, Vertex};
use std::collections::BTreeMap;

/// What a part is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mat {
    Stone,
    Ashlar,
    Rubble,
    Thatch,
    Slate,
    Shingle,
    Daub,
    Limewash,
    Timber,
    Planks,
    Door,
    Bark,
    Flags,
    Sacking,
    Hay,
    Iron,
    Dark,
    Red,
    Gold,
    Blue,
    Linen,
    Ember,
    Clay,
    Mud,
    /// A window with a candle or fire behind it after dark.
    Lit,
}

impl Mat {
    /// One repeat of the picture, in metres.
    pub fn repeat(self) -> f32 {
        match self {
            Mat::Stone => 3.4,
            Mat::Ashlar => 2.6,
            Mat::Rubble => 2.0,
            Mat::Thatch | Mat::Hay => 1.6,
            Mat::Slate => 3.6,
            Mat::Shingle | Mat::Planks => 1.7,
            Mat::Daub | Mat::Limewash => 2.4,
            Mat::Timber => 1.8,
            Mat::Door => 1.6,
            Mat::Bark => 1.2,
            Mat::Flags => 2.6,
            _ => 0.5,
        }
    }
}

/// Parts being gathered, one mesh for each material.
#[derive(Default, Clone)]
pub struct Parts {
    pub meshes: BTreeMap<Mat, MeshData>,
    /// Solid boxes for walking into: middle, half sizes, turn.
    pub solids: Vec<(Mat4, Vec3)>,
}

impl Parts {
    /// A flat face: corners anticlockwise seen from outside, `u` the way its picture runs across.
    pub fn quad(&mut self, m: Mat, c: [Vec3; 4], u: Vec3) {
        let n = (c[1] - c[0]).cross(c[3] - c[0]);
        let n = if n.length_squared() > 1e-10 { n.normalize() } else { (c[2] - c[1]).cross(c[3] - c[1]).normalize_or(Vec3::Z) };
        self.poly(m, &c, n, u);
    }

    pub fn poly(&mut self, m: Mat, c: &[Vec3], n: Vec3, u: Vec3) {
        let u = (u - n * u.dot(n)).normalize_or(n.any_orthonormal_vector());
        let v = n.cross(u);
        let r = 1.0 / m.repeat();
        let mesh = self.meshes.entry(m).or_default();
        let first = mesh.vertices.len() as u32;
        for p in c {
            mesh.vertices.push(Vertex { pos: p.to_array(), normal: n.to_array(), uv: [p.dot(u) * r, -p.dot(v) * r] });
        }
        for i in 1..c.len() as u32 - 1 {
            mesh.indices.extend([first, first + i, first + i + 1]);
        }
    }

    /// A box: `at` places its middle. The picture runs level round the sides.
    pub fn cube(&mut self, m: Mat, at: Mat4, size: Vec3) {
        self.block(m, at, size, false);
    }

    /// A box you can't walk through.
    pub fn wall(&mut self, m: Mat, at: Mat4, size: Vec3) {
        self.block(m, at, size, false);
        self.solids.push((at, size * 0.5));
    }

    /// A beam: the grain runs along its longest side.
    pub fn beam(&mut self, m: Mat, at: Mat4, size: Vec3) {
        self.block(m, at, size, true);
    }

    fn block(&mut self, m: Mat, at: Mat4, size: Vec3, grain: bool) {
        let h = size * 0.5;
        let long = if size.x >= size.y && size.x >= size.z { Vec3::X } else if size.y >= size.z { Vec3::Y } else { Vec3::Z };
        for (n, a) in [(Vec3::X, Vec3::Y), (-Vec3::X, -Vec3::Y), (Vec3::Y, -Vec3::X), (-Vec3::Y, Vec3::X), (Vec3::Z, Vec3::X), (-Vec3::Z, -Vec3::X)] {
            let b = n.cross(a);
            let p = |s: f32, t: f32| at.transform_point3((n + a * s + b * t) * h);
            let along = if grain && long.dot(n).abs() < 0.5 { long } else { a };
            self.quad(m, [p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)], at.transform_vector3(along));
        }
    }

    /// A tapering tube standing on `foot` (cones when a radius is 0), smooth round its side.
    pub fn tube(&mut self, m: Mat, at: Mat4, r0: f32, r1: f32, height: f32, sides: u32, cap: bool) {
        let around = std::f32::consts::TAU * r0.max(r1);
        // whole repeats round it, so the picture meets itself
        let turns = (around / m.repeat()).round().max(1.0);
        let slope = (r0 - r1) / height.max(1e-4);
        let slant = (height * height + (r0 - r1) * (r0 - r1)).sqrt();
        let mesh = self.meshes.entry(m).or_default();
        let first = mesh.vertices.len() as u32;
        for i in 0..=sides {
            let t = i as f32 / sides as f32;
            let (s, c) = (t * std::f32::consts::TAU).sin_cos();
            let n = at.transform_vector3(Vec3::new(c, s, slope)).normalize();
            for (r, z, v) in [(r0, 0.0, slant), (r1, height, 0.0)] {
                mesh.vertices.push(Vertex { pos: at.transform_point3(Vec3::new(c * r, s * r, z)).to_array(), normal: n.to_array(), uv: [t * turns, v / m.repeat()] });
            }
        }
        for i in 0..sides {
            let a = first + i * 2;
            mesh.indices.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]);
        }
        if cap && r1 > 0.0 {
            let ring: Vec<Vec3> = (0..sides).map(|i| {
                let (s, c) = (i as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
                at.transform_point3(Vec3::new(c * r1, s * r1, height))
            }).collect();
            self.poly(m, &ring, at.transform_vector3(Vec3::Z).normalize(), at.transform_vector3(Vec3::X));
        }
    }

    /// A roof with its ridge along X: `w` long, `d` across, rising `rise` from z 0, `thick` through, sagging a little
    /// in the middle as old roofs do. The covering runs down the slope; the gable ends are left open.
    pub fn roof(&mut self, m: Mat, at: Mat4, w: f32, d: f32, rise: f32, thick: f32, sag: f32) {
        let n = 6;
        let x = |i: usize| -w * 0.5 + w * i as f32 / n as f32;
        let dip = |i: usize| -> f32 {
            let t = i as f32 / n as f32 * 2.0 - 1.0;
            -sag * (1.0 - t * t)
        };
        let p = |v: Vec3| at.transform_point3(v);
        let ux = at.transform_vector3(Vec3::X);
        for side in [-1.0f32, 1.0] {
            let out = Vec3::new(0.0, side * rise, d * 0.5).normalize() * thick;
            for i in 0..n {
                let (a, b) = (x(i), x(i + 1));
                let (ea, eb) = (Vec3::new(a, side * d * 0.5, 0.0), Vec3::new(b, side * d * 0.5, 0.0));
                let (ra, rb) = (Vec3::new(a, 0.0, rise + dip(i)), Vec3::new(b, 0.0, rise + dip(i + 1)));
                // the top slopes meet at the raised ridge
                let up = Vec3::Z * out.length() / (d * 0.5 / (rise * rise + d * d * 0.25).sqrt());
                let mut top = [ea + out, eb + out, rb + up, ra + up];
                let mut under = [ea, ra, rb, eb];
                let mut edge = [ea, eb, eb + out, ea + out];
                if side > 0.0 {
                    top.reverse();
                    under.reverse();
                    edge.reverse();
                }
                self.quad(m, top.map(p), ux);
                self.quad(m, under.map(p), ux);
                self.quad(m, edge.map(p), ux);
                for (end, face) in [(0, i == 0), (1, i == n - 1)] {
                    if face {
                        let (e, r) = if end == 0 { (ea, ra) } else { (eb, rb) };
                        let mut c = [e, e + out, r + up, r];
                        if (end == 0) == (side > 0.0) {
                            c.reverse();
                        }
                        self.quad(m, c.map(p), at.transform_vector3(r - e));
                    }
                }
            }
        }
    }

    /// The triangle of wall under a roof's end (at x), facing `face` (1 or -1 along X).
    pub fn gable(&mut self, m: Mat, at: Mat4, x: f32, d: f32, rise: f32, face: f32) {
        let mut c = vec![Vec3::new(x, -d * 0.5, 0.0), Vec3::new(x, d * 0.5, 0.0), Vec3::new(x, 0.0, rise)];
        if face < 0.0 {
            c.reverse();
        }
        let c: Vec<Vec3> = c.into_iter().map(|p| at.transform_point3(p)).collect();
        self.poly(m, &c, at.transform_vector3(Vec3::X * face).normalize(), at.transform_vector3(Vec3::Y * face));
    }

    /// A pointed arch's opening filled with `m`, flat on a wall: `w` wide, `h` to the springing, facing -Y at `at`.
    pub fn arch(&mut self, m: Mat, at: Mat4, w: f32, h: f32) {
        let mut c = vec![Vec3::new(-w * 0.5, 0.0, 0.0), Vec3::new(w * 0.5, 0.0, 0.0)];
        // two arcs, each drawn from the far springing
        for i in 0..=6 {
            let a = i as f32 / 6.0 * std::f32::consts::FRAC_PI_3;
            c.push(Vec3::new(-w * 0.5 + w * a.cos(), 0.0, h + w * a.sin()));
        }
        for i in (0..6).rev() {
            let a = i as f32 / 6.0 * std::f32::consts::FRAC_PI_3;
            c.push(Vec3::new(w * 0.5 - w * a.cos(), 0.0, h + w * a.sin()));
        }
        let c: Vec<Vec3> = c.into_iter().map(|p| at.transform_point3(p)).collect();
        self.poly(m, &c, at.transform_vector3(-Vec3::Y).normalize(), at.transform_vector3(Vec3::X));
    }

    /// The stones round a pointed arch (jambs and voussoirs) standing proud of the wall by `out`.
    pub fn arch_stones(&mut self, m: Mat, at: Mat4, w: f32, h: f32, band: f32, out: f32) {
        for s in [-1.0, 1.0] {
            self.cube(m, at * Mat4::from_translation(Vec3::new(s * (w + band) * 0.5, -out * 0.5, h * 0.5)), Vec3::new(band, out, h));
            for i in 0..5 {
                let a = (i as f32 + 0.5) / 5.0 * std::f32::consts::FRAC_PI_3;
                let r = w + band * 0.5;
                let c = Vec3::new(s * (-w * 0.5 + r * a.cos()), -out * 0.5, h + r * a.sin());
                self.cube(m, at * Mat4::from_translation(c) * Mat4::from_rotation_y(-s * a), Vec3::new(band, out, r * std::f32::consts::FRAC_PI_3 / 5.0 * 1.02));
            }
        }
    }

    pub fn add(&mut self, other: Parts) {
        for (m, d) in other.meshes {
            let mine = self.meshes.entry(m).or_default();
            let first = mine.vertices.len() as u32;
            mine.vertices.extend(d.vertices);
            mine.indices.extend(d.indices.iter().map(|i| i + first));
        }
        self.solids.extend(other.solids);
    }
}

pub fn at(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(x, y, z))
}

/// Placed at a point and turned (radians, anticlockwise from above).
pub fn placed(p: Vec3, turn: f32) -> Mat4 {
    Mat4::from_translation(p) * Mat4::from_rotation_z(turn)
}

/// The turn that makes something whose front faces -Y face along `d`.
pub fn facing(d: Vec2) -> f32 {
    d.x.atan2(-d.y)
}
