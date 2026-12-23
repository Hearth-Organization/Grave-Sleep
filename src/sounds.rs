//! Sounds made from numbers (no recordings in this repo): steps on earth, grass and stone, wind, a fire, rooks and a
//! far bell.

use crate::noise::rand2;
use kira::{self, backend::Backend};
use hearth_audio::{events::SoundEvent, Audio};
use std::f32::consts::TAU;

const RATE: u32 = 44_100;

fn hiss(i: usize, seed: u32) -> f32 {
    rand2(i as i32, seed as i32, 7) * 2.0 - 1.0
}

/// Runs a sound through a gentle low-pass at `hz` (and takes the lows under `floor` out).
fn soften(x: &mut [f32], hz: f32, floor: f32) {
    let (a, b) = (1.0 - (-TAU * hz / RATE as f32).exp(), 1.0 - (-TAU * floor / RATE as f32).exp());
    let (mut l, mut m, mut d) = (0.0, 0.0, 0.0);
    for v in x {
        l += (*v - l) * a;
        m += (l - m) * a;
        d += (m - d) * b;
        *v = m - d;
    }
}

fn finish(mut x: Vec<f32>, peak: f32) -> Vec<kira::Frame> {
    let top = x.iter().fold(1e-6f32, |a, v| a.max(v.abs()));
    x.iter_mut().for_each(|v| *v *= peak / top);
    x.into_iter().map(|v| kira::Frame { left: v, right: v }).collect()
}

/// A loop: its end faded into its start.
fn looped(mut x: Vec<f32>, fade: usize) -> Vec<f32> {
    let n = x.len() - fade;
    for i in 0..fade {
        let t = i as f32 / fade as f32;
        x[i] = x[i] * t.sqrt() + x[n + i] * (1.0 - t).sqrt();
    }
    x.truncate(n);
    x
}

fn step(seed: u32, hz: f32, grit: f32) -> Vec<f32> {
    let mut x: Vec<f32> = (0..RATE as usize / 3).map(|i| {
        let t = i as f32 / RATE as f32;
        // heel, then the ball of the foot
        let e = (-t * 55.0).exp() + 0.7 * if t > 0.09 { (-(t - 0.09) * 38.0).exp() } else { 0.0 };
        let crunch = if rand2((t * 900.0) as i32, seed as i32, 9) < grit { 1.8 } else { 0.5 };
        hiss(i, seed) * e * crunch + (t * TAU * 70.0).sin() * (-t * 42.0).exp() * 0.6
    }).collect();
    soften(&mut x, hz, 55.0);
    x
}

pub fn load<B: Backend>(a: &mut Audio<B>) {
    for (name, hz, grit, db) in [("earth", 900.0, 0.2, -16.0), ("grass", 2600.0, 0.35, -20.0), ("stone", 3400.0, 0.08, -15.0), ("water", 1500.0, 0.6, -10.0)] {
        let sounds: Vec<String> = (0..5).map(|k| {
            let s = format!("step {name} {k}");
            a.add_frames(&s, RATE, finish(step(k * 17 + hz as u32, hz * (0.9 + k as f32 * 0.05), grit), 0.8));
            s
        }).collect();
        a.add_event(SoundEvent { name: format!("step {name}"), sounds, volume: [db - 2.0, db], pitch: [0.93, 1.07], range: 30.0, ..SoundEvent::default() });
    }
    let n = RATE as usize * 14;
    let mut wind: Vec<f32> = (0..n).map(|i| hiss(i, 40)).collect();
    soften(&mut wind, 420.0, 90.0);
    for (i, v) in wind.iter_mut().enumerate() {
        let t = i as f32 / n as f32 * TAU;
        *v *= 0.55 + 0.25 * (t * 2.0).sin() + 0.2 * (t * 5.0 + 1.0).sin();
    }
    a.add_frames("wind", RATE, finish(looped(wind, RATE as usize), 0.5));
    let mut fire: Vec<f32> = (0..RATE as usize * 6).map(|i| hiss(i, 41) * 0.12).collect();
    soften(&mut fire, 700.0, 60.0);
    for k in 0..90 {
        let at = (rand2(k, 1, 42) * (RATE * 6 - 2000) as f32) as usize;
        let loud = rand2(k, 2, 42).powi(3);
        for i in 0..900 {
            fire[at + i] += hiss(i, 43 + k as u32) * (-(i as f32) / 90.0).exp() * loud;
        }
    }
    a.add_frames("fire", RATE, finish(looped(fire, RATE as usize / 2), 0.6));
}
