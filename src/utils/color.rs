use serde::Deserialize;

use crate::utils::math::Vec3;

#[repr(C)]
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(from = "[u8; 4]")]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

impl Rgba {
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn rgba_from_f32(c: [f32; 4]) -> Rgba {
        Rgba {
            r: (c[0].clamp(0.0, 1.0) * 255.0).round() as u8,
            g: (c[1].clamp(0.0, 1.0) * 255.0).round() as u8,
            b: (c[2].clamp(0.0, 1.0) * 255.0).round() as u8,
            a: (c[3].clamp(0.0, 1.0) * 255.0).round() as u8,
        }
    }
}

// ── Methods ─────────────────────────────────────────────────────────────────

impl Rgba {
    pub fn to_vec(self) -> Vec3 {
        Vec3 {
            x: self.r as f32 / 255.0,
            y: self.g as f32 / 255.0,
            z: self.b as f32 / 255.0,
        }
    }
}

// ── Trait Implementations ─────────────────────────────────────────────────────────────────

impl From<[u8; 4]> for Rgba {
    fn from([r, g, b, a]: [u8; 4]) -> Self {
        Self::new(r, g, b, a)
    }
}

impl Default for Rgba {
    fn default() -> Self {
        Rgba::new(255, 255, 255, 255)
    }
}
