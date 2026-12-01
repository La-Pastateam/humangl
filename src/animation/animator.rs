use std::collections::HashMap;

use crate::animation::AnimationClip;

#[derive(Clone, Debug, Default)]
pub struct Animator {
    time: f32,
    current: Option<String>,
    clips: HashMap<String, AnimationClip>,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

impl Animator {
    pub fn new(current: Option<String>, clips: HashMap<String, AnimationClip>) -> Self {
        Self {
            current,
            time: 0.0,
            clips,
        }
    }
}

// ── Methods ─────────────────────────────────────────────────────────────────

impl Animator {
    pub fn time(&self) -> f32 {
        self.time
    }

    pub fn current(&self) -> &Option<String> {
        &self.current
    }

    pub fn clips(&self) -> &HashMap<String, AnimationClip> {
        &self.clips
    }

    pub fn change_to(&mut self, new_current: Option<String>) {
        self.reset();
        self.current = new_current;
    }

    pub fn reset(&mut self) {
        self.time = 0.0;
    }

    pub fn add_clip(&mut self, clip: AnimationClip) {
        self.clips.insert(clip.name().into(), clip);
    }

    pub fn advance(&mut self, dt: f32) -> f32 {
        let duration = self
            .current
            .as_deref()
            .and_then(|name| self.clips.get(name))
            .map_or(0.0, AnimationClip::duration);

        self.time += dt;

        if duration > 0.0 {
            self.time %= duration;
        }

        self.time
    }
}

// ── Trait Implementations ─────────────────────────────────────────────────────────────────
