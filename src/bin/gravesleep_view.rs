//! Takes pictures of the barony: `gravesleep_view <folder> [view,view...]`, SIZE=WxH (default 1600x900).
//! Views stand at a place's ground and look at another; see VIEWS.

use glam::{Vec2, Vec3};
use gravesleep::land::CASTLE;
use gravesleep::world::World;
use hearth_render::*;

/// Name, where from (x, y, height over the ground), what at (x, y, height over the ground), field of view.
const VIEWS: &[(&str, [f32; 3], [f32; 3], f32)] = &[
    ("castle", [-6.0, 122.0, 3.0], [-104.0, 82.0, 9.0], 58.0),
    ("castle_air", [-10.0, -30.0, 48.0], [-112.0, 82.0, 4.0], 50.0),
    ("ward", [-86.0, 60.0, 1.7], [-128.0, 92.0, 6.0], 72.0),
    ("street", [-27.0, 67.0, 1.7], [4.0, 38.0, 9.0], 60.0),
    ("market", [4.0, 41.0, 1.8], [-24.0, 66.0, 3.5], 62.0),
    ("millbrook", [88.0, -72.0, 1.7], [122.0, -97.0, 2.2], 64.0),
    ("church", [140.0, -108.0, 1.7], [168.0, -124.0, 5.5], 66.0),
    ("ford", [-352.0, -76.0, 2.4], [-372.0, -30.0, 0.0], 66.0),
    ("vista", [-168.0, -140.0, 26.0], [-60.0, 400.0, 40.0], 62.0),
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = std::path::PathBuf::from(args.get(1).cloned().unwrap_or_else(|| "shots".into()));
    std::fs::create_dir_all(&out).expect("the pictures' folder");
    let wanted = args.get(2).cloned();
    let (w, h) = std::env::var("SIZE").ok().and_then(|v| v.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).unwrap_or((1600u32, 900u32));
    let t0 = std::time::Instant::now();
    let mut r = Renderer::headless(w, h).expect("a graphics card (or lavapipe)");
    let world = World::new(&mut r, std::path::Path::new("textures")).expect("the barony");
    let tris: usize = world.castle.parts.meshes.values().map(|m| m.indices.len() / 3).sum();
    println!("built in {:.0} s; the castle is {tris} triangles", t0.elapsed().as_secs_f32());

    let sun = Vec3::new(0.52, 0.62, -0.46).normalize();
    for (name, eye, look, fov) in VIEWS {
        if wanted.as_ref().is_some_and(|l| !l.split(',').any(|n| n == *name)) {
            continue;
        }
        let up = |p: &[f32; 3]| Vec3::new(p[0], p[1], world.land.height(p[0], p[1]) + p[2]);
        let (eye, target) = (up(eye), up(look));
        let mut instanced = world.woods.clone();
        let tufts = world.grass(&mut r, Vec2::new(eye.x, eye.y), 42.0).expect("grass");
        let set = tufts.set;
        instanced.push(tufts);
        let fires = world.castle.fires.iter().filter(|f| f.1 > 0.0).map(|(p, s)| PointLight { position: *p + CASTLE.extend(world.land.castle_h) + Vec3::Z * 0.5, color: [1.0, 0.5, 0.18], intensity: 14.0 * s, range: 11.0, spot: None, shadows: false, size: 0.0, along: Vec3::ZERO, across: Vec3::ZERO }).collect();
        let scene = Scene {
            camera: Camera { eye, target, up: Vec3::Z, fov: *fov, near: 0.1, far: 16_000.0 },
            sun: Some(Sun { direction: sun, color: [1.0, 0.86, 0.68], intensity: 2.9 }),
            sky: Some(Sky { physical: true, clouds: 0.55, ground: [0.10, 0.10, 0.07], ..Sky::default() }),
            fog: Some(Fog { color: [0.55, 0.60, 0.66], density: 0.00055, height_falloff: 0.004, base_height: 0.0, max: 0.94, sun_glow: 0.6 }),
            shadows: true,
            shadow_cascades: true,
            ray_tracing: false,
            exposure: 1.35,
            objects: world.objects.clone(),
            lights: fires,
            instanced,
            water: world.water.clone(),
            wind: Vec3::new(3.0, 1.0, 0.0),
            time: 40.0,
            post: Post { ao: 1.0, bloom: 0.05, saturation: 0.94, contrast: 1.04, vignette: 0.12, reflections: 0.4, bounce: 1.0, ..Post::default() },
            ..Scene::default()
        };
        // wait for the ground's sharp pages
        let (mut last, mut same) = (usize::MAX, 0);
        for _ in 0..3000 {
            r.stream_virtual_texture(&scene.camera);
            let now = r.virtual_texture_pages().unwrap_or(0);
            same = if now == last && now > 1 { same + 1 } else { 0 };
            last = now;
            if same >= 90 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        let img = r.render(&scene).expect("a frame");
        let f = out.join(format!("{name}.png"));
        image::save_buffer(&f, &img, w, h, image::ColorType::Rgba8).expect("saving");
        r.remove_instances(set);
        println!("saved {} ({:.0} s)", f.display(), t0.elapsed().as_secs_f32());
    }
}
