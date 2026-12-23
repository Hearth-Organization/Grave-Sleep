//! Smooth noise for the land, the stones and the weathering: gradient noise in two and three dimensions, fractal sums
//! of it, and ridged noise for the mountains. Pure functions of their inputs and a seed, so the barony is the same
//! every time.

#[inline]
fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

#[inline]
fn hash2(x: i32, y: i32, seed: u32) -> u32 {
    hash((x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f))
}

#[inline]
fn hash3(x: i32, y: i32, z: i32, seed: u32) -> u32 {
    hash((x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f) ^ seed.wrapping_mul(0x1656_67b1))
}

/// A number from 0 to 1 for a whole-number place: the same place, the same number.
#[inline]
pub fn rand2(x: i32, y: i32, seed: u32) -> f32 {
    hash2(x, y, seed) as f32 / u32::MAX as f32
}

#[inline]
fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[inline]
fn grad2(h: u32, x: f32, y: f32) -> f32 {
    // eight directions round the circle
    match h & 7 {
        0 => x + y,
        1 => x - y,
        2 => -x + y,
        3 => -x - y,
        4 => x * 1.414,
        5 => -x * 1.414,
        6 => y * 1.414,
        _ => -y * 1.414,
    }
}

/// Gradient noise, about -1 to 1.
pub fn noise2(x: f32, y: f32, seed: u32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (ix, iy) = (x0 as i32, y0 as i32);
    let n00 = grad2(hash2(ix, iy, seed), fx, fy);
    let n10 = grad2(hash2(ix + 1, iy, seed), fx - 1.0, fy);
    let n01 = grad2(hash2(ix, iy + 1, seed), fx, fy - 1.0);
    let n11 = grad2(hash2(ix + 1, iy + 1, seed), fx - 1.0, fy - 1.0);
    let (u, v) = (fade(fx), fade(fy));
    let a = n00 + (n10 - n00) * u;
    let b = n01 + (n11 - n01) * u;
    (a + (b - a) * v) * 0.7
}

#[inline]
fn grad3(h: u32, x: f32, y: f32, z: f32) -> f32 {
    match h % 12 {
        0 => x + y,
        1 => -x + y,
        2 => x - y,
        3 => -x - y,
        4 => x + z,
        5 => -x + z,
        6 => x - z,
        7 => -x - z,
        8 => y + z,
        9 => -y + z,
        10 => y - z,
        _ => -y - z,
    }
}

/// Gradient noise in three dimensions, about -1 to 1 (rock surfaces, cloud of stones in a wall).
pub fn noise3(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let (x0, y0, z0) = (x.floor(), y.floor(), z.floor());
    let (fx, fy, fz) = (x - x0, y - y0, z - z0);
    let (ix, iy, iz) = (x0 as i32, y0 as i32, z0 as i32);
    let (u, v, w) = (fade(fx), fade(fy), fade(fz));
    let mut c = [0.0f32; 8];
    for (k, slot) in c.iter_mut().enumerate() {
        let (dx, dy, dz) = ((k & 1) as i32, ((k >> 1) & 1) as i32, ((k >> 2) & 1) as i32);
        *slot = grad3(hash3(ix + dx, iy + dy, iz + dz, seed), fx - dx as f32, fy - dy as f32, fz - dz as f32);
    }
    let x00 = c[0] + (c[1] - c[0]) * u;
    let x10 = c[2] + (c[3] - c[2]) * u;
    let x01 = c[4] + (c[5] - c[4]) * u;
    let x11 = c[6] + (c[7] - c[6]) * u;
    let y0v = x00 + (x10 - x00) * v;
    let y1v = x01 + (x11 - x01) * v;
    (y0v + (y1v - y0v) * w) * 0.9
}

/// Fractal sum: `octaves` layers, each twice as fine and half as strong. About -1 to 1.
pub fn fbm2(x: f32, y: f32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut freq, mut norm) = (0.0, 1.0, 1.0, 0.0);
    for o in 0..octaves {
        sum += noise2(x * freq, y * freq, seed.wrapping_add(o * 101)) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum / norm
}

/// Ridged fractal noise: sharp crests, 0 to about 1 (the northern mountains).
pub fn ridged2(x: f32, y: f32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut freq, mut norm, mut weight) = (0.0, 1.0, 1.0, 0.0, 1.0f32);
    for o in 0..octaves {
        let n = 1.0 - noise2(x * freq, y * freq, seed.wrapping_add(o * 131)).abs();
        let n = n * n * weight;
        weight = (n * 1.6).clamp(0.0, 1.0);
        sum += n * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.1;
    }
    sum / norm
}

pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
