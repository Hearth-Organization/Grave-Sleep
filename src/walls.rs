//! Walls with real holes in them: doors, windows, arrow slits and pointed arches you can see (and walk) through, and
//! the battlements along their tops.

use crate::mesh::{at, Mat, Parts};
use glam::{Mat4, Vec3};

/// A hole in a wall: its middle along the wall, its sill's height, how wide, how high to the top (or, for a pointed
/// arch, to the springing).
#[derive(Clone, Copy)]
pub struct Hole {
    pub x: f32,
    pub z: f32,
    pub w: f32,
    pub h: f32,
    pub arch: bool,
}

impl Hole {
    pub fn slit(x: f32, z: f32) -> Hole {
        Hole { x, z, w: 0.22, h: 1.5, arch: false }
    }
    pub fn arch(x: f32, z: f32, w: f32, h: f32) -> Hole {
        Hole { x, z, w, h, arch: true }
    }
    fn top(&self) -> f32 {
        self.z + self.h + if self.arch { self.w * 0.866 } else { 0.0 }
    }
}

/// A wall `w` long (X), `h` high from z 0, `t` thick (its outside is -Y), with holes through it.
pub fn panel(p: &mut Parts, m: Mat, dress: Mat, a: Mat4, w: f32, h: f32, t: f32, holes: &[Hole]) {
    let mut xs = vec![-w * 0.5, w * 0.5];
    for o in holes {
        xs.extend([o.x - o.w * 0.5, o.x + o.w * 0.5]);
    }
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    for x in xs.windows(2) {
        let mid = (x[0] + x[1]) * 0.5;
        let mut here: Vec<&Hole> = holes.iter().filter(|o| (o.x - mid).abs() < o.w * 0.5).collect();
        here.sort_by(|a, b| a.z.total_cmp(&b.z));
        let mut z = 0.0;
        for (lo, hi) in here.iter().map(|o| (o.z, o.top())).chain([(h, h)]) {
            if lo - z > 1e-3 {
                p.wall(m, a * at(mid, 0.0, (z + lo) * 0.5), Vec3::new(x[1] - x[0], t, lo - z));
            }
            z = hi;
        }
    }
    for o in holes {
        let f = a * at(o.x, -t * 0.5, o.z);
        if o.arch {
            spandrels(p, m, a * at(o.x, 0.0, o.z + o.h), o.w, t);
            p.arch_stones(dress, f, o.w, o.h, (o.w * 0.16).clamp(0.14, 0.42), 0.1);
        } else if o.w > 0.4 {
            p.cube(dress, f * at(0.0, 0.0, -0.09), Vec3::new(o.w + 0.4, 0.3, 0.18));
            p.cube(dress, f * at(0.0, 0.02, o.h + 0.13), Vec3::new(o.w + 0.5, 0.2, 0.26));
        }
    }
}

/// The stone between a pointed arch and the square hole it stands in: both faces and the arch's underside.
fn spandrels(p: &mut Parts, m: Mat, a: Mat4, w: f32, t: f32) {
    let n = 7;
    let top = w * 0.866;
    for s in [-1.0f32, 1.0] {
        let arc = |i: usize, y: f32| {
            let g = i as f32 / n as f32 * std::f32::consts::FRAC_PI_3;
            Vec3::new(s * (-w * 0.5 + w * g.cos()), y, w * g.sin())
        };
        for i in 0..n {
            for (y, face) in [(-t * 0.5, -1.0f32), (t * 0.5, 1.0)] {
                let mut c = [Vec3::new(s * w * 0.5, y, top), arc(i + 1, y), arc(i, y)];
                if s * face > 0.0 {
                    c.reverse();
                }
                p.poly(m, &c.map(|q| a.transform_point3(q)), a.transform_vector3(Vec3::Y * face).normalize(), a.transform_vector3(Vec3::X * -face));
            }
            let mut c = [arc(i, -t * 0.5), arc(i, t * 0.5), arc(i + 1, t * 0.5), arc(i + 1, -t * 0.5)];
            if s < 0.0 {
                c.reverse();
            }
            p.quad(m, c.map(|q| a.transform_point3(q)), a.transform_vector3(Vec3::Y));
        }
    }
}

/// Battlements along a wall top: a low parapet with merlons standing on it, each with a sloped coping. `a` is the
/// wall's outer top edge, X along it.
pub fn battlements(p: &mut Parts, a: Mat4, w: f32) {
    p.wall(Mat::Stone, a * at(0.0, 0.3, 0.45), Vec3::new(w, 0.6, 0.9));
    // a string course under it
    p.cube(Mat::Ashlar, a * at(0.0, -0.06, -0.12), Vec3::new(w, 0.3, 0.24));
    let n = (w / 2.5).round().max(1.0) as i32;
    let step = w / n as f32;
    for i in 0..n {
        let x = -w * 0.5 + (i as f32 + 0.5) * step;
        // no two merlons weathered quite alike
        let worn = crate::noise::rand2(i, (w * 10.0) as i32, 71) * 0.16;
        p.wall(Mat::Stone, a * at(x, 0.3, 0.9 + 0.5 - worn * 0.5), Vec3::new(step * 0.6, 0.6, 1.0 - worn));
        p.cube(Mat::Ashlar, a * at(x, 0.3, 1.44 - worn), Vec3::new(step * 0.6 + 0.14, 0.76, 0.12));
    }
}

/// Battlements round a tower's top (radius `r`).
pub fn round_battlements(p: &mut Parts, a: Mat4, r: f32) {
    let n = ((r * std::f32::consts::TAU) / 1.25).round() as i32 / 2 * 2;
    for i in 0..n {
        let g = i as f32 / n as f32 * std::f32::consts::TAU;
        let f = a * Mat4::from_rotation_z(g) * at(r - 0.3, 0.0, 0.0);
        let w = r * std::f32::consts::TAU / n as f32;
        let h = if i % 2 == 0 { 1.9 } else { 0.9 };
        p.wall(Mat::Stone, f * at(0.0, 0.0, h * 0.5), Vec3::new(0.6, w * 1.04, h));
        if i % 2 == 0 {
            p.cube(Mat::Ashlar, f * at(0.0, 0.0, h + 0.05), Vec3::new(0.76, w * 1.1, 0.12));
        }
    }
}
