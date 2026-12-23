//! Playing: Sir Roland on foot in the barony, the day turning over him, and the world drawn in close as he goes.

use crate::hour;
use crate::land::{Land, CASTLE};
use crate::nature;
use crate::places::Place;
use crate::world::World as Barony;
use glam::{Mat4, Quat, Vec2, Vec3};
use hearth_audio::{events, Emitter, Listener};
use hearth_physics::{Body, Shape, ShapeKind};
use hearth_world::{Entity, Time, Transform, World};
use hearth_game::{FirstPerson, Game, Input, RendererJobs, View, Walker, WholeScene};
use hearth_render::{Camera, InstancesId, Renderer};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// Roland's height: half his capsule, its width, his eye over its middle (m).
const HALF_TALL: f32 = 0.88;
const WIDE: f32 = 0.27;
const GRASS: f32 = 38.0;
/// Minutes of the clock for each second played (a day in about 48 minutes).
const PACE: f32 = 0.5;

/// The game being played.
pub struct Play {
    pub hour: f32,
    pub paused: bool,
    player: Entity,
    land: Arc<Land>,
    places: Arc<Vec<Place>>,
    lamps: hour::Lamps,
    /// Trees by square of ground, and the trunks solid just now.
    trunks: std::collections::HashMap<(i32, i32), Vec<Mat4>>,
    solid: Vec<Entity>,
    round: Option<Vec2>,
    /// Grass is grown on another thread round where he's got to.
    ask: Sender<Vec2>,
    grown: Receiver<Vec<Mat4>>,
    grass_at: Vec2,
    grass: Option<InstancesId>,
    walked: f32,
    last: Vec3,
    title: f32,
}

pub fn start(g: &mut Game, r: &mut Renderer, b: Barony, at: Vec2, yaw: f32) {
    let w = &mut g.world;
    for (name, (vertices, triangles)) in [("walls", b.solids()), ("ground", b.floor(576.0, 1.5, 0.0)), ("far ground", b.floor(crate::land::HALF, 8.0, 568.0))] {
        let e = w.spawn_named(name, Transform::default());
        w.insert(e, Body::Fixed);
        w.insert(e, Shape::new(ShapeKind::Mesh { vertices, triangles }));
    }
    let z = b.land.height(at.x, at.y) + HALF_TALL + 0.15;
    let player = w.spawn_named("Sir Roland", Transform { translation: at.extend(z), ..Transform::default() });
    w.insert(player, Body::Moved);
    w.insert(player, Shape::new(ShapeKind::Capsule { half_height: HALF_TALL - WIDE, radius: WIDE }));
    w.insert(player, Walker { step_height: 0.42, jump_speed: 5.4, ..Walker::default() });
    w.insert(player, FirstPerson { speed: 2.4, sprint_speed: 5.4, crouch_speed: 1.1, yaw, eye: 0.78, crouch_eye: 0.15, ..FirstPerson::default() });
    let cam = w.spawn_named("eyes", Transform { translation: Vec3::Z * 0.78, ..Transform::default() });
    let _ = w.set_parent(cam, Some(player));
    w.insert(cam, View { fov: 66.0, near: 0.08, far: 16_000.0 });
    w.insert(cam, Listener);
    let wind = w.spawn_named("wind", Transform { translation: Vec3::Z * 3.0, ..Transform::default() });
    let _ = w.set_parent(wind, Some(player));
    w.insert(wind, Emitter { sound: "wind".into(), volume: -14.0, range: 200.0, bus: "ambience".into(), ..Emitter::default() });
    for (p, _) in b.fires() {
        let e = w.spawn_named("fire", Transform { translation: p, ..Transform::default() });
        w.insert(e, Emitter { sound: "fire".into(), volume: -8.0, range: 22.0, ..Emitter::default() });
    }

    let mut trunks: std::collections::HashMap<(i32, i32), Vec<Mat4>> = Default::default();
    for (_, m) in &b.trees {
        let p = m.w_axis;
        trunks.entry(((p.x / 16.0).floor() as i32, (p.y / 16.0).floor() as i32)).or_default().push(*m);
    }
    let (ask, asked) = channel::<Vec2>();
    let (give, grown) = channel();
    let (land, places) = (b.land.clone(), b.places.clone());
    std::thread::spawn(move || {
        while let Ok(mut at) = asked.recv() {
            while let Ok(later) = asked.try_recv() {
                at = later;
            }
            let all: Vec<&Place> = places.iter().collect();
            if give.send(nature::grass(&land, &all, at, GRASS)).is_err() {
                return;
            }
        }
    });
    let _ = ask.send(at);
    let mut scene = b.scene(Camera { fov: 66.0, near: 0.08, far: 16_000.0, ..Camera::default() });
    let first = hour_at_start();
    hour::light(&mut scene, first, &b.lamps());
    // the ground sharp where he starts
    let eye = at.extend(z + 0.8);
    for _ in 0..60 {
        r.stream_virtual_texture(&Camera { eye, target: eye + Quat::from_rotation_z(yaw.to_radians()) * Vec3::Y, ..scene.camera });
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    w.insert_resource(WholeScene(scene));
    w.insert_resource(RendererJobs::default());
    w.insert_resource(Play { hour: first, paused: false, player, land: b.land.clone(), places: b.places.clone(), lamps: b.lamps(), trunks, solid: Vec::new(), round: None, ask, grown, grass_at: at, grass: None, walked: 0.0, last: at.extend(z), title: 0.0 });
    w.insert_resource(b);
    g.update.add("the barony", system);
    g.add_ui("gravesleep", layer);
}

fn hour_at_start() -> f32 {
    std::env::var("HOUR").ok().and_then(|v| v.parse().ok()).unwrap_or(8.5)
}

fn system(w: &mut World) {
    let Some(mut p) = w.remove_resource::<Play>() else { return };
    let dt = w.resource::<Time>().map(|t| t.delta).unwrap_or(0.0);
    let menu = w.resource::<Input>().is_some_and(|i| i.pressed("menu"));
    if menu {
        p.paused = !p.paused;
        if let Some(c) = w.resource_mut::<hearth_game::ui::Pointer>() {
            c.free = p.paused;
        }
    }
    if let Some(f) = w.get_mut::<FirstPerson>(p.player) {
        f.turn = if p.paused { 0.0 } else { 1.0 };
    }
    let here = w.get::<Transform>(p.player).map(|t| t.translation).unwrap_or(p.last);
    if p.paused {
        if let Some(k) = w.get_mut::<Walker>(p.player) {
            k.wish = Vec3::ZERO;
        }
    } else {
        p.hour = (p.hour + dt * PACE / 60.0) % 24.0;
        p.title += dt;
    }

    // his steps, by what he's walking on
    let feet = here - Vec3::Z * HALF_TALL;
    let on_ground = w.get::<Walker>(p.player).is_some_and(|k| k.grounded);
    if on_ground {
        p.walked += here.truncate().distance(p.last.truncate());
        if p.walked > 0.82 {
            p.walked = 0.0;
            let ground = p.land.height(feet.x, feet.y);
            let wet = p.land.water_level(feet.x, feet.y).is_some_and(|l| feet.z < l - 0.05);
            let what = if wet { "step water" } else if feet.z > ground + 0.06 { "step stone" } else if p.land.dirt(feet.x, feet.y) > 0.4 { "step earth" } else { "step grass" };
            events::play_later(w, what, feet);
        }
    }
    p.last = here;

    // the trunks near him are solid
    let flat = here.truncate();
    if p.round.is_none_or(|c| c.distance(flat) > 10.0) {
        p.round = Some(flat);
        for e in p.solid.drain(..) {
            w.despawn(e);
        }
        let (ci, cj) = ((flat.x / 16.0).floor() as i32, (flat.y / 16.0).floor() as i32);
        for (i, j) in (-2..=2).flat_map(|i| (-2..=2).map(move |j| (ci + i, cj + j))) {
            for m in p.trunks.get(&(i, j)).into_iter().flatten() {
                let e = w.spawn_named("trunk", Transform { translation: m.w_axis.truncate() + Vec3::Z * 1.8, ..Transform::default() });
                w.insert(e, Body::Fixed);
                w.insert(e, Shape::new(ShapeKind::Cylinder { half_height: 2.0, radius: 0.24 * m.x_axis.length() }));
                p.solid.push(e);
            }
        }
    }

    // the grass follows him
    if p.grass_at.distance(flat) > 9.0 {
        p.grass_at = flat;
        let _ = p.ask.send(flat);
    }
    if let Some(places) = p.grown.try_iter().last() {
        let old = p.grass.take();
        job(w, move |w, r| {
            if let Some(o) = old {
                r.remove_instances(o);
            }
            let Ok(set) = r.add_instances(&places) else { return };
            let Some(tufts) = w.resource::<Barony>().map(|b| (b.woods.len(), b.tufts(set, GRASS))) else { return };
            if let Some(s) = w.resource_mut::<WholeScene>() {
                s.0.instanced.truncate(tufts.0);
                s.0.instanced.push(tufts.1);
            }
            if let Some(p) = w.resource_mut::<Play>() {
                p.grass = Some(set);
            }
        });
    }
    // the ground's sharp pages for what he's looking at
    job(w, |w, r| {
        if let Some(c) = hearth_game::cameras::final_camera(w) {
            r.stream_virtual_texture(&c);
        }
    });
    let now = w.resource::<Time>().map(|t| t.elapsed as f32).unwrap_or(0.0);
    if let Some(s) = w.resource_mut::<WholeScene>() {
        s.0.time = now;
        hour::light(&mut s.0, p.hour, &p.lamps);
    }
    let _ = &p.places;
    w.insert_resource(p);
}

fn job(w: &mut World, f: impl FnOnce(&mut World, &mut Renderer) + 'static) {
    if let Some(j) = w.resource_mut::<RendererJobs>() {
        j.0.push(Box::new(f));
    }
}

/// The hour as people of 1347 told it: by the church's bells.
pub fn bell(hour: f32) -> &'static str {
    match hour {
        h if h < 2.5 => "Matins",
        h if h < 5.0 => "Lauds",
        h if h < 8.0 => "Prime",
        h if h < 11.0 => "Terce",
        h if h < 14.0 => "Sext",
        h if h < 16.5 => "None",
        h if h < 19.0 => "Vespers",
        h if h < 22.0 => "Compline",
        _ => "Matins",
    }
}

fn layer(ui: &mut egui::Ui, w: &mut World) {
    let Some(p) = w.resource::<Play>() else { return };
    let (hour, paused, title) = (p.hour, p.paused, p.title);
    let at = p.last.truncate();
    let screen = ui.ctx().content_rect();
    let paint = ui.painter().clone();
    let ink = |a: f32| egui::Color32::from_rgba_unmultiplied(232, 222, 200, (a.clamp(0.0, 1.0) * 255.0) as u8);
    let serif = |s: f32| egui::FontId::proportional(s * screen.height() / 900.0);
    let text = |pos: egui::Pos2, anchor, s: &str, size: f32, a: f32| {
        paint.text(pos + egui::vec2(1.5, 1.5), anchor, s, serif(size), egui::Color32::from_black_alpha((a.clamp(0.0, 1.0) * 170.0) as u8));
        paint.text(pos, anchor, s, serif(size), ink(a));
    };
    let c = screen.center();
    let show = ((title - 0.5) / 1.5).clamp(0.0, 1.0) * ((7.5 - title) / 1.5).clamp(0.0, 1.0);
    if show > 0.0 && !paused {
        text(c - egui::vec2(0.0, screen.height() * 0.16), egui::Align2::CENTER_CENTER, "GRAVESLEEP", 64.0, show);
        text(c - egui::vec2(0.0, screen.height() * 0.09), egui::Align2::CENTER_CENTER, if at.distance(CASTLE) < 60.0 { "Castle Ashford, October 1347" } else { "The barony of Ashford, October 1347" }, 24.0, show);
    }
    text(screen.right_bottom() - egui::vec2(24.0, 20.0), egui::Align2::RIGHT_BOTTOM, &format!("{}  {}:{:02}", bell(hour), hour as u32, (hour.fract() * 60.0) as u32), 18.0, 0.55);
    if paused {
        paint.rect_filled(screen, 0.0, egui::Color32::from_black_alpha(150));
        text(c - egui::vec2(0.0, 150.0), egui::Align2::CENTER_CENTER, "Paused", 44.0, 1.0);
        let mut close = false;
        egui::Area::new(egui::Id::unique("pause")).fixed_pos(c - egui::vec2(110.0, 70.0)).show(ui.ctx(), |ui| {
            for (label, k) in [("Go on", 0), ("Two hours later", 1), ("Leave the game", 2)] {
                if ui.add_sized([220.0, 44.0], egui::Button::new(egui::RichText::new(label).size(20.0))).clicked() {
                    match k {
                        0 => close = true,
                        1 => {
                            if let Some(p) = w.resource_mut::<Play>() {
                                p.hour = (p.hour + 2.0) % 24.0;
                            }
                        }
                        _ => std::process::exit(0),
                    }
                }
                ui.add_space(8.0);
            }
        });
        if close {
            if let Some(p) = w.resource_mut::<Play>() {
                p.paused = false;
            }
            if let Some(c) = w.resource_mut::<hearth_game::ui::Pointer>() {
                c.free = false;
            }
        }
    }
}
