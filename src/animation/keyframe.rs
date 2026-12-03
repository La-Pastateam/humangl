use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize)]
pub struct KeyFrame {
    #[serde(default)]
    root: [f32; 3],
    duration: f32,
    bones: HashMap<String, [f32; 3]>,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

// ── Methods ─────────────────────────────────────────────────────────────────

impl KeyFrame {
    pub fn root(&self) -> [f32; 3] {
        self.root
    }

    pub fn duration(&self) -> f32 {
        self.duration
    }

    pub fn bones(&self) -> &HashMap<String, [f32; 3]> {
        &self.bones
    }
}
