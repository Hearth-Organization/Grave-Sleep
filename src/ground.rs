//! The ground's picture, painted a page at a time as the camera comes near (Hearth Engine's virtual texture): real
//! photographs of grass, mud, ploughland, leaf litter, rock and snow, mixed by what the land is at each spot.

use crate::land::{dist_to, Land, FIELDS, HALF, ROAD, TOWN_LINE};
use crate::nature::woods;
use crate::noise::{fbm2, lerp, noise2, smoothstep};
use glam::{Vec2, Vec3};
use hearth_render::vt::{PageSource, PAGE};
use std::path::Path;
use std::sync::Arc;

/// A photograph and its half sizes (linear light).
pub struct Photo {
    levels: Vec<(usize, Vec<[f32; 3]>)>,
    repeat: f32,
    pub mean: Vec3,
}

fn to_linear(b: u8) -> f32 {
    (b as f32 / 255.0).powf(2.2)
}

impl Photo {
    /// Loads a photo and brings its average colour to `want` (linear), so the land's palette is ours to choose.
    pub fn load(dir: &Path, name: &str, repeat: f32, want: [f32; 3]) -> Photo {
        let (mut n, mut px) = match image::open(dir.join(name).join("color.jpg")) {
            Ok(i) => {
                let i = i.resize_exact(1024, 1024, image::imageops::FilterType::Triangle).to_rgb8();
                (1024, i.pixels().map(|p| p.0.map(to_linear)).collect::<Vec<_>>())
            }
            Err(_) => (1, vec![want]),
        };
        let mean = px.iter().fold(Vec3::ZERO, |a, p| a + Vec3::from(*p)) / px.len() as f32;
        // toward the wanted colour, and a third of the way to grey first, so a photo's own cast doesn't fight it
        for p in &mut px {
            let v = Vec3::from(*p) / mean;
            let v = v.lerp(Vec3::splat((v.x + v.y + v.z) / 3.0), 0.35);
            *p = (v * Vec3::from(want)).to_array();
        }
        let mut levels = vec![(n, px.clone())];
        while n > 1 {
            let h = n / 2;
            px = (0..h * h).map(|i| {
                let (x, y) = (i % h * 2, i / h * 2);
                [0, 1, 2].map(|k| (px[y * n + x][k] + px[y * n + x + 1][k] + px[(y + 1) * n + x][k] + px[(y + 1) * n + x + 1][k]) * 0.25)
            }).collect();
            n = h;
            levels.push((n, px.clone()));
        }
        let m = levels.last().unwrap().1[0];
        Photo { levels, repeat, mean: m.into() }
    }

    /// The colour at a place, seen at `texel` metres a dot.
    fn at(&self, x: f32, y: f32, texel: f32) -> Vec3 {
        let full = self.levels[0].0 as f32;
        let l = ((texel * full / self.repeat).max(1.0).log2().round() as usize).min(self.levels.len() - 1);
        let (n, px) = &self.levels[l];
        let (u, v) = ((x / self.repeat).rem_euclid(1.0) * *n as f32, (-y / self.repeat).rem_euclid(1.0) * *n as f32);
        let (i, j) = (u as usize, v as usize);
        let (fx, fy) = (u.fract(), v.fract());
        let g = |i: usize, j: usize| Vec3::from(px[(j % n) * n + i % n]);
        g(i, j).lerp(g(i + 1, j), fx).lerp(g(i, j + 1).lerp(g(i + 1, j + 1), fx), fy)
    }
    /// The same, broken up so its repeats don't show: two turned copies mixed by noise.
    fn broken(&self, x: f32, y: f32, texel: f32) -> Vec3 {
        let a = self.at(x, y, texel);
        let q = Vec2::new(x, y).rotate(Vec2::new(0.8, 0.6)) * 0.83 + 7.3;
        a.lerp(self.at(q.x, q.y, texel), smoothstep(-0.12, 0.12, noise2(x / 3.7, y / 3.7, 91)))
    }
}

/// Close to the eye the painted ground (6 cm a dot) is sharpened by the photographs themselves: grass blades, clods and
/// grit, laid over it as a pattern, whichever suits the colour painted there.
pub const DETAIL: &str = r#"
fn hearth_surface(s: Surface) -> Surface {
    var o = s;
    let d = distance(s.world, frame.camera.xyz);
    let a = textureSample(glow_tex, base_sampler, s.world.xy / 2.1).rgb;
    let turned = vec2<f32>(s.world.x * 0.8 - s.world.y * 0.6, s.world.x * 0.6 + s.world.y * 0.8);
    let b = textureSample(glow_tex, base_sampler, turned / 3.3 + vec2<f32>(0.31, 0.77)).rgb;
    let t = mix(a, b, smoothstep(0.35, 0.65, damp_noise(s.world * 0.4))) * 2.0;
    let sum = max(s.albedo.r + s.albedo.g + s.albedo.b, 1e-4);
    let green = smoothstep(0.02, 0.12, (s.albedo.g - s.albedo.r * 0.86) / sum);
    let rocky = 1.0 - smoothstep(0.10, 0.19, (s.albedo.r - s.albedo.b) / sum);
    let v = mix(mix(t.g, t.r, green), t.b, rocky * (1.0 - green));
    let near = 1.0 - smoothstep(14.0, 60.0, d);
    o.albedo = s.albedo * mix(1.0, clamp(v, 0.25, 2.2), near * 0.95);
    // the low spots of mud hold water
    o.rough = mix(s.rough, 0.78, near * (1.0 - green) * (1.0 - smoothstep(0.45, 0.75, v)));
    return o;
}
"#;

/// The pattern picture for `DETAIL`: how light grass, mud and rock are at each dot, against their average.
pub fn detail_picture(dir: &Path) -> Vec<u8> {
    let n = 1024u32;
    let mut out = vec![255u8; (n * n * 4) as usize];
    for (k, name) in ["grass", "mud", "rock"].into_iter().enumerate() {
        let Ok(i) = image::open(dir.join(name).join("color.jpg")) else {
            out.iter_mut().skip(k).step_by(4).for_each(|b| *b = 128);
            continue;
        };
        let i = i.resize_exact(n, n, image::imageops::FilterType::Triangle).to_rgb8();
        let v: Vec<f32> = i.pixels().map(|p| p.0.map(to_linear).iter().sum::<f32>()).collect();
        let mean = v.iter().sum::<f32>() / v.len() as f32;
        for (j, x) in v.iter().enumerate() {
            out[j * 4 + k] = (x / mean * 127.5).clamp(0.0, 255.0) as u8;
        }
    }
    out
}

const KINDS: usize = 7;

pub struct Ground {
    pub land: Arc<Land>,
    photos: [Photo; KINDS],
    dry: Photo,
    pub pages: u32,
}

impl Ground {
    pub fn new(land: Arc<Land>, dir: &Path) -> Ground {
        let p = |n, r, t| Photo::load(dir, n, r, t);
        Ground {
            land,
            photos: [
                p("grass", 2.6, [0.080, 0.108, 0.030]),
                p("mud", 2.4, [0.150, 0.114, 0.076]),
                p("field", 3.0, [0.115, 0.082, 0.054]),
                p("leaves", 2.4, [0.140, 0.092, 0.038]),
                p("rock", 7.0, [0.135, 0.130, 0.118]),
                p("snow", 5.0, [0.74, 0.77, 0.82]),
                p("mud", 1.7, [0.090, 0.072, 0.052]),
            ],
            dry: p("dry_grass", 3.1, [0.185, 0.162, 0.076]),
            pages: 512,
        }
    }

    /// How much of each kind of ground is at a place, smooth enough to be worked out on a coarse grid.
    fn coarse(&self, x: f32, y: f32) -> [f32; 6] {
        let l = &self.land;
        let p = Vec2::new(x, y);
        let h = l.height(x, y);
        let bank = l.water_level(x, y).map_or(0.0, |w| 1.0 - smoothstep(0.1, 0.9, h - w));
        [l.rock(x, y), l.snow(x, y, h), woods(p) * l.is_wild(x, y, -4.0) as u8 as f32, bank, dist_to(p, &TOWN_LINE), dist_to(p, &ROAD)]
    }

    pub fn color(&self, x: f32, y: f32, texel: f32, c: &[f32; 6]) -> Vec3 {
        let l = &self.land;
        let ph = |k: usize| self.photos[k].broken(x, y, texel);
        let fine = if texel < 0.7 { noise2(x / 0.45, y / 0.45, 92) } else { 0.0 };
        let patch = fbm2(x / 23.0, y / 23.0, 3, 93);
        // grass: greener in the hollows, bleached on the rises, worn in patches
        let dryness = smoothstep(-0.25, 0.35, patch + noise2(x / 210.0, y / 210.0, 94) * 0.6 + fine * 0.1);
        let mut g = ph(0).lerp(self.dry.broken(x, y, texel), dryness * 0.72);
        let edge = |v: f32, w: f32| smoothstep(0.5 - w, 0.5 + w, v + fine * 0.16 + patch * 0.15);
        g = g.lerp(ph(3), edge(c[2], 0.35));
        g = g.lerp(ph(4), edge(c[0], 0.25));
        let f = l.field(x, y);
        if f > 0.0 {
            let (_, _, turn) = FIELDS.into_iter().min_by(|a, b| a.0.distance(Vec2::new(x, y)).total_cmp(&b.0.distance(Vec2::new(x, y)))).unwrap();
            let v = Vec2::new(x, y).rotate(Vec2::from_angle(-turn)).y;
            // ridge and furrow, stubble pale on the ridges
            let furrow = (v * std::f32::consts::TAU / 0.9).sin();
            let soil = ph(2) * (1.0 + 0.28 * furrow) + self.dry.at(x, y, texel) * (furrow * 0.5 + fine * 0.5).max(0.0) * 0.55;
            g = g.lerp(soil, f);
        }
        g = g.lerp(ph(6), edge(c[3], 0.3));
        let d = l.dirt(x, y);
        if d > 0.0 {
            // roads: mud with two wheel ruts holding water, grass surviving down the middle
            let across = c[4].min(c[5]);
            let rut = (1.0 - ((across - 0.75).abs() / 0.28).min(1.0)) * (d > 0.4) as u8 as f32;
            let mud = ph(1).lerp(ph(6), (rut * 0.8 + smoothstep(0.1, 0.5, patch) * 0.4).min(1.0));
            g = g.lerp(mud, smoothstep(0.18, 0.62, d + fine * 0.2 + patch * 0.1));
        }
        g.lerp(ph(5), edge(c[1], 0.3))
    }

    /// The whole land out to `half` metres each way, `n` dots across (for the far hills and the fog's edge).
    pub fn far_picture(&self, half: f32, n: usize) -> Vec<u8> {
        let texel = half * 2.0 / n as f32;
        let mut out = Vec::with_capacity(n * n * 4);
        for j in 0..n {
            for i in 0..n {
                let (x, y) = (-half + (i as f32 + 0.5) * texel, half - (j as f32 + 0.5) * texel);
                let c = self.coarse(x, y);
                push(&mut out, self.color(x, y, texel, &c));
            }
        }
        out
    }
}

fn push(out: &mut Vec<u8>, c: Vec3) {
    out.extend(c.to_array().map(|v| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8));
    out.push(255);
}

impl PageSource for Ground {
    fn pages(&self) -> u32 {
        self.pages
    }
    fn page(&self, mip: u32, px: u32, py: u32) -> Option<Vec<u8>> {
        let n = (self.pages >> mip).max(1);
        if px >= n || py >= n {
            return None;
        }
        let size = HALF * 2.0 / n as f32;
        let texel = size / PAGE as f32;
        let (x0, y0) = (-HALF + px as f32 * size, -HALF + py as f32 * size);
        const G: usize = 9;
        let grid: Vec<[f32; 6]> = (0..G * G).map(|k| self.coarse(x0 + size * (k % G) as f32 / (G - 1) as f32, y0 + size * (k / G) as f32 / (G - 1) as f32)).collect();
        let mut out = Vec::with_capacity((PAGE * PAGE * 4) as usize);
        for ty in 0..PAGE {
            for tx in 0..PAGE {
                let (fx, fy) = ((tx as f32 + 0.5) / PAGE as f32, (ty as f32 + 0.5) / PAGE as f32);
                let (gx, gy) = (fx * (G - 1) as f32, fy * (G - 1) as f32);
                let (i, j) = (gx as usize, gy as usize);
                let (ax, ay) = (gx.fract(), gy.fract());
                let c: [f32; 6] = std::array::from_fn(|k| lerp(lerp(grid[j * G + i][k], grid[j * G + i + 1][k], ax), lerp(grid[(j + 1) * G + i][k], grid[(j + 1) * G + i + 1][k], ax), ay));
                push(&mut out, self.color(x0 + fx * size, y0 + fy * size, texel, &c));
            }
        }
        Some(out)
    }
}
