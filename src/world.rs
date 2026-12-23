//! The whole barony put onto the graphics card: the land, its waters, the castle, the towns, the woods.

use crate::castle::{self, Castle};
use crate::ground::Ground;
use crate::land::{closest_on, Land, CASTLE, HALF, LAKE, LAKE_RADIUS, MARSH, MARSH_RADIUS, RIVER};
use crate::look::Look;
use crate::mesh::{Mat, Parts};
use crate::nature::{self, DEAD};
use crate::places::{self, Place};
use glam::{Mat4, Vec2, Vec3};
use hearth_render::{vt::VtArea, Camera, Instanced, InstancesId, Material, MeshData, Object, Post, Renderer, Scene, Vertex, Water};
use std::path::Path;
use std::sync::Arc;

pub struct World {
    pub land: Arc<Land>,
    pub castle: Castle,
    pub places: Arc<Vec<Place>>,
    /// Every tree's kind and place.
    pub trees: Vec<(usize, Mat4)>,
    pub objects: Vec<Object>,
    pub woods: Vec<Instanced>,
    pub water: Vec<Water>,
    pub tuft: hearth_render::MeshId,
    windows: Vec<usize>,
    pub look: Look,
}

/// How far the full-detail trees reach (m).
const NEAR_TREES: f32 = 110.0;

impl World {
    pub fn new(r: &mut Renderer, textures: &Path) -> Result<World, String> {
        let land = Arc::new(Land::new());
        let look = Look::load(r, textures);
        let (mut objects, mut windows) = (Vec::new(), Vec::new());

        let ground = Arc::new(Ground::new(land.clone(), textures));
        r.set_virtual_texture(ground.clone(), VtArea { min: Vec2::splat(-HALF), size: Vec2::splat(HALF * 2.0) });
        let base = look.photo("grass", [1.0; 3], 0.0);
        let near = Material { color: [1.0; 4], texture: None, virtual_texture: true, metal_rough_map: None, roughness: 0.95, occlusion_in_red: false, uv_scale: 2.6, normal_strength: 0.8, ..base };
        let detail = r.add_data_texture(&crate::ground::detail_picture(textures), 1024, 1024, hearth_render::DataKind::Linear)?;
        let near = Material { emissive_map: Some(detail), shader: Some(r.add_material_shader(crate::ground::DETAIL)?), ..near };
        // three rings of ground, finer toward the middle, each tucked just under the one inside it
        for (half, step, hole) in [(576.0, 1.5, 0.0), (HALF, 8.0, 568.0)] {
            for m in tiles(&land, half, step, hole) {
                objects.push(Object { mesh: r.add_mesh(&m)?, transform: Mat4::IDENTITY, material: near.clone() });
            }
        }
        let far_half = 14_000.0;
        let far = r.add_texture(&ground.far_picture(far_half, 1024), 1024, 1024)?;
        for m in tiles(&land, far_half, 100.0, HALF - 50.0) {
            objects.push(Object { mesh: r.add_mesh(&m)?, transform: Mat4::IDENTITY, material: Material { texture: Some(far), color: [1.0; 4], roughness: 1.0, ..Material::default() } });
        }

        let castle = castle::build();
        let home = Mat4::from_translation(CASTLE.extend(land.castle_h));
        put(r, &look, &castle.parts, home, &mut objects, &mut windows)?;
        let places = Arc::new(vec![places::ashford(&land), places::millbrook(&land), places::hamlets(&land)]);
        for p in places.iter() {
            put(r, &look, &p.parts, Mat4::IDENTITY, &mut objects, &mut windows)?;
        }
        flags(r, &look, &castle, home, &mut objects)?;

        // the woods: grown trees near, simple ones beyond
        let all: Vec<&Place> = places.iter().collect();
        let spots = nature::trees(&land, &all);
        let leaf = r.add_texture(&nature::leaf_picture(512), 512, 512)?;
        let mut woods = Vec::new();
        for (k, kind) in nature::kinds().iter().enumerate() {
            let at: Vec<Mat4> = spots.iter().filter(|s| s.0 == k).map(|s| s.1).collect();
            if at.is_empty() {
                continue;
            }
            for part in at.chunks(20_000) {
                let set = r.add_instances(part)?;
                let c = kind.leaf;
                let leaves = Material { color: [c[0], c[1], c[2], 1.0], roughness: 0.8, texture: Some(leaf), alpha_cutoff: 0.42, double_sided: true, sway: 0.003, through: 0.5, ..Material::default() };
                woods.push(Instanced { mesh: r.add_mesh(&kind.bark)?, material: look.of(Mat::Bark), set, max_distance: if k == DEAD { 700.0 } else { NEAR_TREES * 2.0 }, min_distance: 0.0, crowd: None });
                if k != DEAD {
                    woods.push(Instanced { mesh: r.add_mesh(&kind.leaves)?, material: leaves.clone(), set, max_distance: NEAR_TREES, min_distance: 0.0, crowd: None });
                    woods.push(Instanced { mesh: r.add_mesh(&kind.far)?, material: Material { sway: 0.0, ..leaves }, set, max_distance: 6000.0, min_distance: NEAR_TREES, crowd: None });
                }
            }
        }
        let tuft = r.add_mesh(&nature::tuft())?;
        let water = waters(&land);
        Ok(World { land, castle, places, trees: spots, objects, woods, water, tuft, windows, look })
    }

    /// Grass round the eye, for one picture or until the player has walked on.
    pub fn grass(&self, r: &mut Renderer, eye: Vec2, reach: f32) -> Result<Instanced, String> {
        let all: Vec<&Place> = self.places.iter().collect();
        let set = r.add_instances(&nature::grass(&self.land, &all, eye, reach))?;
        Ok(self.tufts(set, reach))
    }

    /// A set of tufts as something to draw.
    pub fn tufts(&self, set: InstancesId, reach: f32) -> Instanced {
        let material = Material { color: [0.135, 0.158, 0.048, 1.0], roughness: 0.95, double_sided: true, no_shadow: true, sway: 0.02, through: 0.5, ..Material::default() };
        Instanced { mesh: self.tuft, material, set, max_distance: reach, min_distance: 0.0, crowd: None }
    }
}

fn put(r: &mut Renderer, look: &Look, p: &Parts, at: Mat4, out: &mut Vec<Object>, windows: &mut Vec<usize>) -> Result<(), String> {
    for (m, d) in &p.meshes {
        if *m == Mat::Lit {
            windows.push(out.len());
        }
        out.push(Object { mesh: r.add_mesh(d)?, transform: at, material: look.of(*m) });
    }
    Ok(())
}

/// Aldric's flags: a gold chevron on red, lifting in the wind.
fn flags(r: &mut Renderer, look: &Look, c: &Castle, home: Mat4, out: &mut Vec<Object>) -> Result<(), String> {
    const N: usize = 256;
    let mut px = Vec::with_capacity(N * N * 4);
    for j in 0..N {
        for i in 0..N {
            let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
            let on = (v - (0.3 + (u - 0.5).abs() * 0.95)).abs() < 0.1;
            let weave = 0.93 + 0.07 * ((i + j) % 2) as f32;
            px.extend(if on { [196.0, 146.0, 48.0] } else { [118.0, 20.0, 18.0] }.map(|c: f32| (c * weave) as u8));
            px.push(255);
        }
    }
    let arms = r.add_texture(&px, N as u32, N as u32)?;
    let mut poles = Parts::default();
    for (k, f) in c.flags.iter().enumerate() {
        poles.tube(Mat::Timber, crate::mesh::at(f.at.x, f.at.y, f.at.z), 0.08, 0.05, f.pole, 8, true);
        let mut m = MeshData::default();
        let (n, h) = (20u32, 6u32);
        for j in 0..=h {
            for i in 0..=n {
                let (u, v) = (i as f32 / n as f32, j as f32 / h as f32);
                let wave = (u * 7.0 + k as f32 * 1.9 - v * 0.8).sin() * 0.16 * u * f.size[0].sqrt();
                let slope = (u * 7.0 + k as f32 * 1.9 - v * 0.8).cos() * 0.5 * u;
                m.vertices.push(Vertex { pos: [f.at.x + u * f.size[0] * 0.95, f.at.y + wave + u * 0.4, f.at.z + f.pole - 0.1 - v * f.size[1] - u * u * 0.35], normal: Vec3::new(slope, -1.0, 0.15).normalize().to_array(), uv: [u, v] });
            }
        }
        for j in 0..h {
            for i in 0..n {
                let a = j * (n + 1) + i;
                m.indices.extend([a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2]);
            }
        }
        out.push(Object { mesh: r.add_mesh(&m)?, transform: home, material: Material { color: [1.0; 4], texture: Some(arms), ..look.of(Mat::Red) } });
    }
    put(r, look, &poles, home, out, &mut Vec::new())
}

/// The land out to `half` metres as square tiles at `step` metres, leaving out the middle `hole`. Every tile hangs a
/// skirt, so rings of different fineness meet without gaps.
fn tiles(land: &Land, half: f32, step: f32, hole: f32) -> Vec<MeshData> {
    let per = 64usize;
    let across = ((half * 2.0 / step) as usize).div_ceil(per);
    let mut out = Vec::new();
    for tj in 0..across {
        for ti in 0..across {
            let x0 = -half + (ti * per) as f32 * step;
            let y0 = -half + (tj * per) as f32 * step;
            let h = |i: i32, j: i32| land.height(x0 + i as f32 * step, y0 + j as f32 * step);
            let n = per as i32;
            let hs: Vec<f32> = (-1..=n + 1).flat_map(|j| (-1..=n + 1).map(move |i| (i, j))).map(|(i, j)| h(i, j)).collect();
            let g = |i: i32, j: i32| hs[((j + 1) * (n + 3) + i + 1) as usize];
            let mut m = MeshData::default();
            let mut add = |i: i32, j: i32, drop: f32| {
                let (x, y) = (x0 + i as f32 * step, y0 + j as f32 * step);
                let nrm = Vec3::new(g(i - 1, j) - g(i + 1, j), g(i, j - 1) - g(i, j + 1), 2.0 * step).normalize();
                m.vertices.push(Vertex { pos: [x, y, g(i, j) - drop], normal: nrm.to_array(), uv: [x / half * 0.5 + 0.5, 0.5 - y / half * 0.5] });
            };
            for j in 0..=n {
                for i in 0..=n {
                    add(i, j, 0.0);
                }
            }
            let edge: Vec<(i32, i32)> = (0..n).map(|i| (i, 0)).chain((0..n).map(|j| (n, j))).chain((0..n).map(|i| (n - i, n))).chain((0..n).map(|j| (0, n - j))).collect();
            for &(i, j) in &edge {
                add(i, j, step * 2.0);
            }
            let id = |i: i32, j: i32| (j * (n + 1) + i) as u32;
            for j in 0..n {
                for i in 0..n {
                    let (cx, cy) = (x0 + (i as f32 + 0.5) * step, y0 + (j as f32 + 0.5) * step);
                    if cx.abs() + step * 0.5 <= hole && cy.abs() + step * 0.5 <= hole {
                        continue;
                    }
                    m.indices.extend([id(i, j), id(i + 1, j), id(i, j + 1), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)]);
                }
            }
            if m.indices.is_empty() {
                continue;
            }
            let s = ((n + 1) * (n + 1)) as u32;
            let e = edge.len();
            for k in 0..e {
                let (a, b) = (id(edge[k].0, edge[k].1), id(edge[(k + 1) % e].0, edge[(k + 1) % e].1));
                let (c, d) = (s + k as u32, s + ((k + 1) % e) as u32);
                m.indices.extend([a, c, b, b, c, d]);
            }
            out.push(m);
        }
    }
    out
}

/// The river in short level reaches (the land hides their edges), the lake and the marsh's pools.
fn waters(land: &Land) -> Vec<Water> {
    let still = Water { absorb: [0.9, 0.55, 0.6], color: [0.025, 0.035, 0.022], ripples: 0.35, foam: 0.0, planar: false, ..Water::default() };
    let mut out = vec![Water { center: LAKE.extend(land.lake_level), size: [LAKE_RADIUS * 2.6; 2], ..still }];
    // only the valley's reaches: the mountain stream is too steep for level sheets
    let mut y = 900.0f32;
    let step = 60.0;
    while y - step > -HALF {
        let mid = y - step * 0.5;
        // where the river's line crosses this reach
        let w = RIVER.windows(2).find(|w| mid <= w[0].y && mid >= w[1].y).unwrap();
        let x = w[0].x + (w[1].x - w[0].x) * (w[0].y - mid) / (w[0].y - w[1].y);
        let along = closest_on(Vec2::new(x, mid), &RIVER).2;
        let d = (w[1] - w[0]).normalize();
        out.push(Water { center: Vec3::new(x, mid, land.river_level(along)), size: [Land::river_width(along) + 26.0, step], flow: [d.x * 0.9, d.y * 0.9], ripples: 0.6, ..still });
        y -= step;
    }
    let along = closest_on(MARSH, &RIVER).2;
    out.push(Water { center: MARSH.extend(land.river_level(along) + 0.32), size: [MARSH_RADIUS * 2.0; 2], ripples: 0.15, ..still });
    out
}

impl World {
    /// The castle's fires in the world: place and size.
    pub fn fires(&self) -> Vec<(Vec3, f32)> {
        self.castle.fires.iter().filter(|f| f.1 > 0.0).map(|(p, s)| (*p + CASTLE.extend(self.land.castle_h) + Vec3::Z * 0.4, *s)).collect()
    }

    /// What's lit after dark.
    pub fn lamps(&self) -> crate::hour::Lamps {
        crate::hour::Lamps { fires: self.fires(), windows: self.windows.clone() }
    }

    /// Everything to draw, before the hour lights it.
    pub fn scene(&self, camera: Camera) -> Scene {
        Scene {
            camera,
            shadows: true,
            shadow_cascades: true,
            ray_tracing: false,
            objects: self.objects.clone(),
            instanced: self.woods.clone(),
            water: self.water.clone(),
            wind: Vec3::new(3.0, 1.0, 0.0),
            time: 40.0,
            post: Post { ao: 1.0, bloom: 0.05, saturation: 0.94, contrast: 1.04, vignette: 0.12, reflections: 0.4, bounce: 1.0, ..Post::default() },
            ..Scene::default()
        }
    }

    /// What can't be walked through: the ground, and every wall, beam and barrel.
    pub fn solids(&self) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let (mut v, mut t) = (Vec::new(), Vec::new());
        let home = Mat4::from_translation(CASTLE.extend(self.land.castle_h));
        let all = self.castle.parts.solids.iter().map(|s| (home * s.0, s.1)).chain(self.places.iter().flat_map(|p| p.parts.solids.iter().copied()));
        for (m, h) in all {
            let first = v.len() as u32;
            for k in 0..8 {
                let s = Vec3::new(if k & 1 == 0 { -1.0 } else { 1.0 }, if k & 2 == 0 { -1.0 } else { 1.0 }, if k & 4 == 0 { -1.0 } else { 1.0 });
                v.push(m.transform_point3(s * h));
            }
            for q in [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]] {
                t.push([first + q[0], first + q[1], first + q[2]]);
                t.push([first + q[0], first + q[2], first + q[3]]);
            }
        }
        (v, t)
    }

    /// The ground as a grid of triangles: `step` metres out to `half`, without the middle `hole`.
    pub fn floor(&self, half: f32, step: f32, hole: f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let n = (half * 2.0 / step) as u32;
        let mut v = Vec::with_capacity(((n + 1) * (n + 1)) as usize);
        for j in 0..=n {
            for i in 0..=n {
                let (x, y) = (-half + i as f32 * step, -half + j as f32 * step);
                v.push(Vec3::new(x, y, if x.abs() < hole - step * 2.0 && y.abs() < hole - step * 2.0 { 0.0 } else { self.land.height(x, y) }));
            }
        }
        let mut t = Vec::new();
        for j in 0..n {
            for i in 0..n {
                let (x, y) = (-half + (i as f32 + 0.5) * step, -half + (j as f32 + 0.5) * step);
                if x.abs() + step * 0.5 <= hole && y.abs() + step * 0.5 <= hole {
                    continue;
                }
                let a = j * (n + 1) + i;
                t.extend([[a, a + 1, a + n + 1], [a + 1, a + n + 2, a + n + 1]]);
            }
        }
        (v, t)
    }
}
