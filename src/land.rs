//! The barony of Ashford: the shape of the land and where everything is.
//!
//! Metres, X east, Y north, Z up (Hearth Engine's axes), the map's middle at (0, 0), 4,096 m across (about two and a
//! half miles). The places are the Godot version's (hearth-workspace `gravesleep/notes/world/README.md`; there, Z ran
//! south, so every north value here is that note's Z with its sign turned).
//!
//! The land is a function: `Land::height(x, y)` gives the ground anywhere, the same every time. Mountains to the
//! north with snow on the peaks, hills round the edges, the valley in the middle with the river down its west side,
//! Castle Ashford on its hill, the town of Ashford terraced down the road below it, Millbrook on its flat by the
//! church, the hamlets, a lake and a marsh.

use crate::noise::{fbm2, lerp, noise2, ridged2, smoothstep};
use glam::Vec2;

/// Half the map's width (m).
pub const HALF: f32 = 2048.0;

pub const CASTLE: Vec2 = Vec2::new(-110.0, 80.0);
/// Half the curtain wall's side (m): the walls are 64 m square.
pub const CASTLE_HALF: f32 = 32.0;
pub const VILLAGE: Vec2 = Vec2::new(120.0, -95.0);
pub const CHURCH: Vec2 = Vec2::new(168.0, -122.0);
pub const CRYPT: Vec2 = Vec2::new(205.0, 25.0);
pub const THORNBY: Vec2 = Vec2::new(640.0, -250.0);
pub const WENDFORD: Vec2 = Vec2::new(-430.0, -120.0);
pub const WATCHTOWER: Vec2 = Vec2::new(300.0, 430.0);
pub const FORD: Vec2 = Vec2::new(-366.0, -52.0);
pub const LAKE: Vec2 = Vec2::new(-640.0, 430.0);
pub const LAKE_RADIUS: f32 = 150.0;
pub const MARSH: Vec2 = Vec2::new(-250.0, -720.0);
pub const MARSH_RADIUS: f32 = 170.0;

/// Ashford's high street: the road from the castle gate down to the bend (the market square) and on toward Millbrook.
pub const TOWN_LINE: [Vec2; 3] = [Vec2::new(-37.0, 75.5), Vec2::new(-5.0, 50.0), Vec2::new(24.0, 12.5)];

/// The road from the castle gate through Ashford to Millbrook.
pub const ROAD: [Vec2; 9] = [
    Vec2::new(-78.0, 80.0),
    Vec2::new(-66.0, 80.0),
    Vec2::new(-40.0, 78.0),
    Vec2::new(-37.0, 75.5),
    Vec2::new(-5.0, 50.0),
    Vec2::new(30.0, 5.0),
    Vec2::new(62.0, -45.0),
    Vec2::new(88.0, -80.0),
    Vec2::new(120.0, -95.0),
];
/// Out of the valley to the south-east: the King's Road.
pub const KINGS_ROAD: [Vec2; 5] = [Vec2::new(120.0, -95.0), Vec2::new(260.0, -330.0), Vec2::new(420.0, -640.0), Vec2::new(760.0, -1300.0), Vec2::new(1000.0, -2048.0)];
/// North from the castle into the mountains.
pub const NORTH_ROAD: [Vec2; 5] = [Vec2::new(-66.0, 80.0), Vec2::new(-58.0, 300.0), Vec2::new(60.0, 700.0), Vec2::new(250.0, 1150.0), Vec2::new(330.0, 2048.0)];
/// West over the ford to Wendford and beyond.
pub const WEST_ROAD: [Vec2; 6] = [Vec2::new(-40.0, 78.0), Vec2::new(-200.0, 30.0), Vec2::new(-366.0, -52.0), Vec2::new(-430.0, -120.0), Vec2::new(-900.0, -300.0), Vec2::new(-2048.0, -520.0)];
/// East from Millbrook to Thornby.
pub const EAST_ROAD: [Vec2; 5] = [Vec2::new(120.0, -95.0), Vec2::new(380.0, -180.0), Vec2::new(640.0, -250.0), Vec2::new(1100.0, -300.0), Vec2::new(2048.0, -220.0)];

/// The river, from the mountains in the north down the valley's west side to the southern edge.
pub const RIVER: [Vec2; 11] = [
    Vec2::new(-250.0, 2048.0),
    Vec2::new(-300.0, 1500.0),
    Vec2::new(-330.0, 900.0),
    Vec2::new(-380.0, 420.0),
    Vec2::new(-378.0, 120.0),
    Vec2::new(-366.0, -52.0),
    Vec2::new(-340.0, -300.0),
    Vec2::new(-300.0, -600.0),
    Vec2::new(-210.0, -1100.0),
    Vec2::new(-150.0, -1600.0),
    Vec2::new(-100.0, -2048.0),
];

/// Millbrook's fields: centre, size (m) and turn (radians).
pub const FIELDS: [(Vec2, Vec2, f32); 3] = [
    (Vec2::new(55.0, -120.0), Vec2::new(70.0, 46.0), 0.25),
    (Vec2::new(160.0, -165.0), Vec2::new(60.0, 40.0), -0.3),
    (Vec2::new(75.0, -20.0), Vec2::new(54.0, 36.0), 0.1),
];

/// The cave mouths on the hillsides (place, the way the mouth faces).
pub const CAVES: [(Vec2, f32); 3] = [(Vec2::new(520.0, 880.0), -2.6), (Vec2::new(-720.0, 1060.0), -0.4), (Vec2::new(960.0, -880.0), 2.4)];

/// The land: the height and kind of ground anywhere.
pub struct Land {
    pub castle_h: f32,
    pub village_h: f32,
    /// The river's water level at each point of `RIVER`, falling all the way downstream.
    river_levels: Vec<f32>,
    pub lake_level: f32,
}

/// The closest point on a line of points, how far it is, and how far along the line (0 at the start, in metres).
pub fn closest_on(p: Vec2, pts: &[Vec2]) -> (Vec2, f32, f32) {
    let (mut best, mut out, mut along, mut walked) = (f32::MAX, pts[0], 0.0, 0.0);
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let len = ab.length();
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        let q = a + ab * t;
        let d = p.distance_squared(q);
        if d < best {
            best = d;
            out = q;
            along = walked + t * len;
        }
        walked += len;
    }
    (out, best.sqrt(), along)
}

pub fn dist_to(p: Vec2, pts: &[Vec2]) -> f32 {
    closest_on(p, pts).1
}

impl Default for Land {
    fn default() -> Self {
        Land::new()
    }
}

impl Land {
    pub fn new() -> Land {
        let mut l = Land { castle_h: 0.0, village_h: 0.0, river_levels: Vec::new(), lake_level: 0.0 };
        l.castle_h = l.raw(CASTLE.x, CASTLE.y);
        l.village_h = l.raw(VILLAGE.x, VILLAGE.y);
        // the river's level: the lowest ground along its line so far, a metre and a half under it, never rising
        let mut level = f32::MAX;
        for p in RIVER {
            level = level.min(l.raw(p.x, p.y) - 1.5);
            l.river_levels.push(level);
        }
        l.lake_level = l.raw(LAKE.x, LAKE.y) - 2.0;
        l
    }

    /// The hills, valleys and mountains before anything is cut into them.
    pub fn raw(&self, x: f32, y: f32) -> f32 {
        let p = Vec2::new(x, y);
        // the valley: gentle rises and dips
        let mut h = fbm2(x / 420.0, y / 420.0, 4, 11) * 9.0 + fbm2(x / 95.0, y / 95.0, 3, 12) * 1.6;
        // the northern mountains: ridged crests rising from about 700 m north, snow-capped by the map's edge
        let north = smoothstep(650.0, 1750.0, y + noise2(x / 500.0, 3.0, 13) * 160.0);
        if north > 0.0 {
            let ridge = ridged2(x / 520.0, y / 520.0, 5, 14);
            h += north * (140.0 + 520.0 * ridge * north);
        }
        // hills round the other edges
        let edge = (x.abs()).max(-y);
        let hills = smoothstep(1150.0, 2000.0, edge + noise2(x / 300.0, y / 300.0, 15) * 140.0);
        h += hills * (55.0 + 70.0 * fbm2(x / 260.0, y / 260.0, 4, 16).abs());
        // the castle's hill
        let dc = p.distance(CASTLE);
        h += 24.0 * (-(dc / 85.0) * (dc / 85.0)).exp();
        // a low rise where the watchtower stands
        let dw = p.distance(WATCHTOWER);
        h += 14.0 * (-(dw / 70.0) * (dw / 70.0)).exp();
        h
    }

    /// The river's water level at the closest point of its line.
    pub fn river_level(&self, along: f32) -> f32 {
        let mut walked = 0.0;
        for i in 0..RIVER.len() - 1 {
            let len = RIVER[i].distance(RIVER[i + 1]);
            if along <= walked + len {
                return lerp(self.river_levels[i], self.river_levels[i + 1], (along - walked) / len);
            }
            walked += len;
        }
        *self.river_levels.last().unwrap()
    }

    /// How wide the river is (m), from the mountain stream to the broad lower river.
    pub fn river_width(along: f32) -> f32 {
        lerp(10.0, 30.0, (along / 4300.0).clamp(0.0, 1.0))
    }

    /// The ground's height (m) anywhere.
    pub fn height(&self, x: f32, y: f32) -> f32 {
        let p = Vec2::new(x, y);
        let mut h = self.raw(x, y);
        // the castle's plateau: level inside the walls, easing back to the hillside
        let dc = p.distance(CASTLE);
        if dc < 112.0 {
            h = lerp(h, self.castle_h, 1.0 - smoothstep(50.0, 112.0, dc));
        }
        // Millbrook's flat
        let dv = p.distance(VILLAGE);
        if dv < 80.0 {
            h = lerp(h, self.village_h + noise2(x / 9.0, y / 9.0, 17) * 0.3, (1.0 - smoothstep(48.0, 78.0, dv)) * 0.9);
        }
        // Ashford's high street, terraced down the hill: level across the street, falling along it
        let (tq, td, _) = closest_on(p, &TOWN_LINE);
        if td < 46.0 {
            let raw = self.raw(tq.x, tq.y);
            // up by the gate the street has already climbed onto the castle's skirts
            let street = lerp(raw, self.castle_h, 1.0 - smoothstep(50.0, 112.0, tq.distance(CASTLE)));
            h = lerp(h, street + noise2(x / 7.0, y / 7.0, 18) * 0.25, (1.0 - smoothstep(24.0, 44.0, td)) * 0.93);
        }
        // the hamlets' flats
        for (c, r) in [(THORNBY, 60.0), (WENDFORD, 52.0)] {
            let d = p.distance(c);
            if d < r + 25.0 {
                let ch = self.raw(c.x, c.y);
                h = lerp(h, ch, (1.0 - smoothstep(r * 0.7, r + 25.0, d)) * 0.85);
            }
        }
        // roads: worn a little into the ground and smoothed across
        let road = self.road_distance(p);
        if road < 7.0 {
            h -= (1.0 - smoothstep(2.0, 7.0, road)) * 0.18;
        }
        // the lake's bowl
        let dl = p.distance(LAKE) + noise2(x / 60.0, y / 60.0, 19) * 22.0;
        if dl < LAKE_RADIUS + 60.0 {
            let shore = 1.0 - smoothstep(LAKE_RADIUS - 10.0, LAKE_RADIUS + 60.0, dl);
            let bottom = self.lake_level - 1.0 - 5.0 * (1.0 - smoothstep(0.0, LAKE_RADIUS, dl));
            h = lerp(h, bottom.min(h), shore);
        }
        // the marsh: low and nearly flat, pools among the reeds
        let dm = p.distance(MARSH) + noise2(x / 80.0, y / 80.0, 20) * 40.0;
        if dm < MARSH_RADIUS + 50.0 {
            let (_, _, along) = closest_on(MARSH, &RIVER);
            let level = self.river_level(along) + 0.4;
            h = lerp(h, level + noise2(x / 14.0, y / 14.0, 21) * 0.45, 1.0 - smoothstep(MARSH_RADIUS - 30.0, MARSH_RADIUS + 50.0, dm));
        }
        // the river: its bed, its banks and the meadows it has cut through the valley
        let (_, rd, along) = closest_on(p, &RIVER);
        let w = Land::river_width(along) * 0.5 + noise2(along / 40.0, 0.5, 22) * 2.0;
        // its edges wander
        let rd = (rd + noise2(x / 17.0, y / 17.0, 26) * 3.4 + noise2(x / 5.0, y / 5.0, 27) * 0.8).max(0.0);
        if rd < w + 60.0 {
            let level = self.river_level(along);
            let ford = 1.0 - smoothstep(10.0, 40.0, p.distance(FORD));
            let depth = lerp(2.6, 0.45, ford);
            let bed = level - depth * (1.0 - (rd / w).powi(2)).max(0.0);
            if rd < w {
                h = bed.min(h);
            } else {
                // banks climb back up over a few metres, the meadow beyond eases into the valley
                let bank = level + 0.6 + (rd - w) * 0.35;
                h = lerp(bank.min(h), h, smoothstep(0.0, 60.0, rd - w));
            }
        }
        h
    }

    /// The river's water level where it runs nearest this point, and whether the point is in the water.
    pub fn water_level(&self, x: f32, y: f32) -> Option<f32> {
        let p = Vec2::new(x, y);
        let (_, rd, along) = closest_on(p, &RIVER);
        if rd < Land::river_width(along) * 0.5 + 6.0 {
            return Some(self.river_level(along));
        }
        if p.distance(LAKE) < LAKE_RADIUS + 70.0 {
            return Some(self.lake_level);
        }
        None
    }

    /// How far to the nearest road (m).
    pub fn road_distance(&self, p: Vec2) -> f32 {
        [dist_to(p, &ROAD), dist_to(p, &KINGS_ROAD), dist_to(p, &NORTH_ROAD), dist_to(p, &WEST_ROAD), dist_to(p, &EAST_ROAD)].into_iter().fold(f32::MAX, f32::min)
    }

    /// 0 to 1: how much a place is a beaten-earth road or yard.
    pub fn dirt(&self, x: f32, y: f32) -> f32 {
        let p = Vec2::new(x, y);
        let wobble = noise2(x / 6.0, y / 6.0, 23) * 0.8;
        let mut m = 1.0 - smoothstep(1.6, 3.2, self.road_distance(p) + wobble);
        // inside the castle's walls: a trodden, muddy bailey
        let c = p - CASTLE;
        if c.x.abs() < CASTLE_HALF && c.y.abs() < CASTLE_HALF {
            m = m.max(0.72 + noise2(x / 5.0, y / 5.0, 24) * 0.25);
        }
        // Millbrook's lanes and green, Ashford's square
        m = m.max((1.0 - smoothstep(10.0, 22.0, p.distance(VILLAGE) + wobble * 3.0)) * 0.75);
        m = m.max((1.0 - smoothstep(7.0, 15.0, p.distance(TOWN_LINE[1]))) * 0.8);
        m.clamp(0.0, 1.0)
    }

    /// 0 to 1: ploughed field (strips of furrows).
    pub fn field(&self, x: f32, y: f32) -> f32 {
        let p = Vec2::new(x, y);
        let mut m: f32 = 0.0;
        for (c, size, turn) in FIELDS {
            let d = (p - c).rotate(Vec2::from_angle(-turn));
            let ex = (d.x.abs() - size.x * 0.5).max(d.y.abs() - size.y * 0.5);
            m = m.max(1.0 - smoothstep(-1.0, 1.5, ex));
        }
        m
    }

    /// 0 to 1: bare rock (steep slopes and high crags).
    pub fn rock(&self, x: f32, y: f32) -> f32 {
        let e = 1.5;
        let dx = self.height(x + e, y) - self.height(x - e, y);
        let dy = self.height(x, y + e) - self.height(x, y - e);
        let slope = (dx * dx + dy * dy).sqrt() / (2.0 * e);
        let h = self.height(x, y);
        smoothstep(0.72, 1.15, slope).max(smoothstep(380.0, 520.0, h) * 0.6)
    }

    /// 0 to 1: snow lying on the peaks (late October: only the highest).
    pub fn snow(&self, x: f32, y: f32, h: f32) -> f32 {
        smoothstep(470.0, 560.0, h + noise2(x / 80.0, y / 80.0, 25) * 40.0)
    }

    /// Whether wild trees may grow here (not in towns, fields, roads, water or on the castle's hill).
    pub fn is_wild(&self, x: f32, y: f32, margin: f32) -> bool {
        let p = Vec2::new(x, y);
        if p.distance(CASTLE) < 95.0 + margin || p.distance(VILLAGE) < 70.0 + margin || dist_to(p, &TOWN_LINE) < 42.0 + margin {
            return false;
        }
        if p.distance(THORNBY) < 70.0 + margin || p.distance(WENDFORD) < 62.0 + margin || p.distance(WATCHTOWER) < 35.0 + margin {
            return false;
        }
        if self.road_distance(p) < 6.0 + margin || self.field(x, y) > 0.0 {
            return false;
        }
        if p.distance(LAKE) < LAKE_RADIUS + 25.0 + margin || p.distance(MARSH) < MARSH_RADIUS + margin {
            return false;
        }
        let (_, rd, along) = closest_on(p, &RIVER);
        if rd < Land::river_width(along) * 0.5 + 5.0 + margin {
            return false;
        }
        true
    }

    /// The ground's normal (unit, Z up).
    pub fn normal(&self, x: f32, y: f32) -> glam::Vec3 {
        let e = 1.0;
        let dx = self.height(x + e, y) - self.height(x - e, y);
        let dy = self.height(x, y + e) - self.height(x, y - e);
        glam::Vec3::new(-dx / (2.0 * e), -dy / (2.0 * e), 1.0).normalize()
    }
}
