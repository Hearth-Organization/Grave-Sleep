//! Gravesleep. `gravesleep` plays; `gravesleep --walk <folder>` has Roland walk by himself and saves a picture every
//! few seconds (for testing without a window). HOUR=0..24 starts at that hour.

use glam::Vec2;
use gravesleep::{play, sounds, world::World};
use hearth_game::{Game, Settings};
use hearth_render::{Renderer, Upscale};
use std::path::{Path, PathBuf};

/// The photo textures: beside the program, or in the folder it's run from.
fn textures() -> PathBuf {
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("textures")));
    beside.filter(|p| p.is_dir()).unwrap_or_else(|| "textures".into())
}

/// Where Roland starts: in the ward before the keep, facing it.
const START: (Vec2, f32) = (Vec2::new(-92.0, 73.0), 75.0);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--walk") {
        return walk(Path::new(args.get(2).map(String::as_str).unwrap_or("walk")));
    }
    let start = Settings { width: 1600, height: 900, fullscreen: true, capture_mouse: true, upscale: Upscale::Quality, ..Settings::default() };
    let (settings, problem) = Settings::load(&Settings::path("Gravesleep"), start);
    if let Some(p) = problem {
        eprintln!("{p}");
    }
    let result = hearth_game::run(Game::new("Gravesleep"), settings, |g, r, audio| {
        if let Some(a) = audio {
            sounds::load(a);
        }
        match World::new(r, &textures()) {
            Ok(b) => play::start(g, r, b, START.0, START.1),
            Err(e) => eprintln!("the barony couldn't be built: {e}"),
        }
    });
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

/// Out of the castle gate and down Ashford's street, by himself.
fn walk(out: &Path) {
    use hearth_world::Transform;
    use hearth_game::{FirstPerson, RendererJobs, Walker};
    std::fs::create_dir_all(out).expect("the pictures' folder");
    let (w, h) = (1280, 720);
    let mut r = Renderer::headless(w, h).expect("a graphics card (or lavapipe)");
    let mut g = Game::new("Gravesleep");
    let b = World::new(&mut r, &textures()).expect("the barony");
    let land = b.land.clone();
    play::start(&mut g, &mut r, b, START.0, START.1);
    let road = [Vec2::new(-90.0, 78.7), Vec2::new(-76.0, 80.0), Vec2::new(-50.0, 79.5), Vec2::new(-37.0, 75.5), Vec2::new(-5.0, 50.0), Vec2::new(24.0, 12.5)];
    let mut next = 0;
    for k in 0..60 * 75 {
        let e = g.world.query::<FirstPerson>().next().map(|(e, _)| e).unwrap();
        let at = g.world.get::<Transform>(e).unwrap().translation;
        if next < road.len() && at.truncate().distance(road[next]) < 1.5 {
            next += 1;
        }
        // held W, turning toward the next point
        let to = road.get(next).copied().unwrap_or(at.truncate());
        let d = to - at.truncate();
        if d.length() > 0.5 {
            g.world.get_mut::<FirstPerson>(e).unwrap().yaw = (-d.x).atan2(d.y).to_degrees();
        }
        let going = next < road.len();
        let i = g.input_mut();
        i.set(hearth_game::Control::Key(winit::keyboard::KeyCode::KeyW), going && k > 30);
        g.tick(1.0 / 60.0);
        RendererJobs::run(&mut g.world, &mut r);
        if k % 480 == 300 {
            let img = hearth_game::ui::screenshot(&mut g, &mut r, 2).expect("a picture");
            image::save_buffer(out.join(format!("{:03}.png", k / 60)), &img, w, h, image::ColorType::Rgba8).expect("saving");
            let up = at.z - 0.88 - land.height(at.x, at.y);
            println!("{:3} s: at {:.1}, {:.1}, {up:+.2} m off the ground, standing {}, point {next} {:?}", k / 60, at.x, at.y, g.world.get::<Walker>(e).unwrap().grounded, g.notes);
        }
    }
    println!("{}", if next == road.len() { "walked all the way" } else { "STUCK" });
}
