use crate::animation::KeyFrame;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct AnimationClip {
    name: String,
    #[serde(default)]
    looping: bool,
    #[serde(skip)]
    ends: Vec<f32>,
    keyframes: Vec<KeyFrame>,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

impl AnimationClip {}

// ── Methods ─────────────────────────────────────────────────────────────────

impl AnimationClip {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn looping(&self) -> bool {
        self.looping
    }

    pub fn keyframes(&self) -> &[KeyFrame] {
        &self.keyframes
    }

    pub fn ends(&self) -> &Vec<f32> {
        &self.ends
    }

    pub fn change_ends(&mut self, ends: Vec<f32>) {
        self.ends = ends;
    }

    pub fn duration(&self) -> f32 {
        self.keyframes.iter().map(|frame| frame.duration()).sum()
    }

    pub fn duration_at(&self, idx: usize) -> f32 {
        let mut duration = 0.0;
        let mut i = 0;

        while i <= idx {
            duration += self.keyframes[i].duration();
            i += 1;
        }

        duration
    }
}
