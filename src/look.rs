//! What everything is made of: the photo textures (tools/fetch_textures.py) and each material's look.

use crate::mesh::Mat;
use hearth_render::{DataKind, Material, MaterialKind, Renderer, TextureId};
use std::collections::HashMap;
use std::path::Path;

struct Set {
    color: Option<TextureId>,
    normal: Option<TextureId>,
    arm: Option<TextureId>,
    height: Option<TextureId>,
}

pub struct Look {
    sets: HashMap<&'static str, Set>,
}

const NAMES: [&str; 14] = ["stone", "ashlar", "rubble", "thatch", "slate", "daub", "door", "timber", "planks", "bark", "flags", "sacking", "mud", "grass"];

impl Look {
    pub fn load(r: &mut Renderer, dir: &Path) -> Look {
        let mut sets = HashMap::new();
        for n in NAMES {
            let read = |f: &str| image::open(dir.join(n).join(f)).ok().map(|i| i.to_rgba8());
            let color = read("color.jpg").and_then(|i| r.add_texture(&i, i.width(), i.height()).ok());
            let mut data = |f: &str, k| read(f).and_then(|i| r.add_data_texture(&i, i.width(), i.height(), k).ok());
            let normal = data("normal.jpg", DataKind::Normal);
            let arm = data("arm.jpg", DataKind::Linear);
            let height = data("height.jpg", DataKind::Linear);
            if color.is_none() {
                eprintln!("no textures/{n}: run python3 tools/fetch_textures.py");
            }
            sets.insert(n, Set { color, normal, arm, height });
        }
        Look { sets }
    }

    pub fn photo(&self, name: &str, tint: [f32; 3], depth: f32) -> Material {
        let s = &self.sets[name];
        let lit = if s.color.is_some() { tint } else { tint.map(|t| t * 0.2) };
        Material { color: [lit[0], lit[1], lit[2], 1.0], roughness: 1.0, metallic: 0.0, texture: s.color, normal_map: s.normal, metal_rough_map: s.arm, occlusion_in_red: true, height_map: s.height.filter(|_| depth > 0.0), height_scale: depth, ..Material::default() }
    }

    pub fn of(&self, m: Mat) -> Material {
        let plain = |c: [f32; 3], roughness: f32, metallic: f32| Material { color: [c[0], c[1], c[2], 1.0], roughness, metallic, ..Material::default() };
        let cloth = |c: [f32; 3]| Material { double_sided: true, kind: MaterialKind::Cloth, normal_map: self.sets["sacking"].normal, through: 0.25, ..plain(c, 0.95, 0.0) };
        match m {
            Mat::Stone => Material { damp: 0.25, damp_height: 0.0, ..self.photo("stone", [0.82, 0.80, 0.76], 0.05) },
            Mat::Ashlar => self.photo("ashlar", [1.7, 1.62, 1.5], 0.0),
            Mat::Rubble => self.photo("rubble", [1.25, 1.22, 1.15], 0.05),
            Mat::Thatch => Material { normal_strength: 1.4, ..self.photo("thatch", [2.0, 1.62, 1.15], 0.0) },
            Mat::Hay => self.photo("thatch", [4.6, 3.5, 1.7], 0.0),
            Mat::Slate => Material { metal_rough_map: None, occlusion_in_red: false, roughness: 0.82, ..self.photo("slate", [0.55, 0.55, 0.58], 0.0) },
            Mat::Shingle => self.photo("planks", [0.72, 0.68, 0.62], 0.0),
            Mat::Planks => self.photo("planks", [0.75, 0.66, 0.54], 0.0),
            Mat::Daub => Material { damp: 0.35, damp_height: 0.0, ..self.photo("daub", [0.72, 0.60, 0.44], 0.0) },
            Mat::Limewash => Material { damp: 0.35, damp_height: 0.0, ..self.photo("daub", [1.12, 1.04, 0.90], 0.0) },
            Mat::Timber => self.photo("timber", [0.95, 0.74, 0.55], 0.0),
            Mat::Door => self.photo("door", [0.55, 0.45, 0.36], 0.0),
            Mat::Bark => self.photo("bark", [1.1, 0.95, 0.8], 0.0),
            Mat::Flags => self.photo("flags", [0.62, 0.62, 0.66], 0.0),
            Mat::Sacking => self.photo("sacking", [0.8, 0.74, 0.62], 0.0),
            Mat::Mud => self.photo("mud", [0.8, 0.7, 0.6], 0.0),
            Mat::Iron => plain([0.055, 0.052, 0.05], 0.55, 0.75),
            Mat::Dark => plain([0.006, 0.006, 0.007], 1.0, 0.0),
            Mat::Red => cloth([0.26, 0.025, 0.02]),
            Mat::Gold => cloth([0.55, 0.33, 0.05]),
            Mat::Blue => cloth([0.03, 0.06, 0.17]),
            Mat::Linen => cloth([0.52, 0.46, 0.35]),
            Mat::Clay => plain([0.24, 0.10, 0.055], 0.7, 0.0),
            Mat::Lit => plain([0.012, 0.010, 0.008], 1.0, 0.0),
            Mat::Ember => Material { emissive: [6.0, 1.5, 0.2], ..plain([0.1, 0.03, 0.01], 1.0, 0.0) },
        }
    }
}
