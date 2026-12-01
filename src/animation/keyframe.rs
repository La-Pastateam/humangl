use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize)]
pub struct KeyFrame {
    duration: f32,
    bones: HashMap<String, [f32; 3]>,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

// ── Methods ─────────────────────────────────────────────────────────────────

impl KeyFrame {
    pub fn duration(&self) -> f32 {
        self.duration
    }

    pub fn bones(&self) -> &HashMap<String, [f32; 3]> {
        &self.bones
    }
}
