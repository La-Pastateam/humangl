use std::collections::HashMap;

use crate::animation::AnimationClip;

#[derive(Clone, Debug)]
pub struct Animator {
    time: f32,
    speed: f32,
    current: Option<String>,
    clips: HashMap<String, AnimationClip>,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

impl Animator {
    pub fn new(current: Option<String>, clips: HashMap<String, AnimationClip>) -> Self {
        Self {
            current,
            time: 0.0,
            speed: 1.0,
            clips,
        }
    }
}

// ── Methods ─────────────────────────────────────────────────────────────────

impl Animator {
    pub fn current(&self) -> &Option<String> {
        &self.current
    }

    pub fn time(&self) -> f32 {
        self.time
    }

    pub fn speed(&self) -> f32 {
        self.speed
    }

    pub fn clips(&self) -> &HashMap<String, AnimationClip> {
        &self.clips
    }

    pub fn current_clip(&self) -> Option<&AnimationClip> {
        self.current
            .as_deref()
            .and_then(|name| self.clips.get(name))
    }

    pub fn change_to(&mut self, new_current: Option<String>) {
        self.reset();
        self.current = new_current;
    }

    pub fn change_speed(&mut self, new_speed: f32) {
        self.speed = new_speed.clamp(-5.0, 5.0);
    }

    pub fn reset(&mut self) {
        self.time = 0.0;
    }

    pub fn add_clip(&mut self, clip: AnimationClip) {
        self.clips.insert(clip.name().into(), clip);
    }

    pub fn advance(&mut self, dt: f32) -> f32 {
        let Some((duration, looping)) = self
            .current_clip()
            .map(|clip| (clip.duration(), clip.looping()))
        else {
            return self.time;
        };

        self.time += dt * self.speed;
        if duration > 0.0 {
            self.time = if looping {
                self.time.rem_euclid(duration)
            } else {
                self.time.clamp(0.0, duration)
            };
        }
        self.time
    }

    pub fn is_finished(&self) -> bool {
        self.current_clip().is_some_and(|clip| {
            !clip.looping()
                && if self.speed >= 0.0 {
                    self.time >= clip.duration()
                } else {
                    self.time <= 0.0
                }
        })
    }
}

// ── Trait Implementations ─────────────────────────────────────────────────────────────────
