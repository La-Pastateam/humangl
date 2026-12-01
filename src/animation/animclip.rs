use crate::animation::KeyFrame;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct AnimationClip {
    name: String,
    duration: f32,
    #[serde(default)]
    looping: bool,
    keyframes: Vec<KeyFrame>,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

impl AnimationClip {}

// ── Methods ─────────────────────────────────────────────────────────────────

impl AnimationClip {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn duration(&self) -> f32 {
        self.duration
    }
    pub fn looping(&self) -> bool {
        self.looping
    }
    pub fn keyframes(&self) -> &[KeyFrame] {
        &self.keyframes
    }
}
