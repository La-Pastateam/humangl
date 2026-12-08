use serde::Deserialize;

use crate::utils::math::{Vector3, lerp};
use crate::{animation::KeyFrame, skeleton::Skeleton};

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

    pub fn duration(&self) -> f32 {
        self.ends.last().copied().unwrap_or(0.0)
    }

    fn segment_count(&self) -> usize {
        if self.looping() {
            self.keyframes.len()
        } else {
            self.keyframes.len().saturating_sub(1)
        }
    }

    pub fn compute_ends(&mut self) {
        let count = self.segment_count();
        self.ends = self.keyframes[..count]
            .iter()
            .map(KeyFrame::duration)
            .scan(0.0, |total, d| {
                *total += d;
                Some(*total)
            })
            .collect();
    }

    fn sample(&self, time: f32) -> (&KeyFrame, &KeyFrame, f32) {
        let first = &self.keyframes[0];
        if self.ends.is_empty() {
            return (first, first, 0.0);
        }

        let i = self
            .ends
            .partition_point(|&end| end <= time)
            .min(self.ends.len() - 1);
        let from = &self.keyframes[i];
        let to = &self.keyframes[(i + 1) % self.keyframes.len()];

        let segment = from.duration();
        let start = self.ends[i] - segment;
        let progress = if segment > 0.0 {
            ((time - start) / segment).clamp(0.0, 1.0)
        } else {
            1.0
        };

        (from, to, progress)
    }

    pub fn apply_pose(&self, time: f32, skeleton: &mut Skeleton) {
        if self.keyframes.is_empty() {
            return;
        }

        let (from, to, progress) = self.sample(time);
        for bone in skeleton.bones_mut() {
            if let (Some(a), Some(b)) =
                (from.bones().get(bone.label()), to.bones().get(bone.label()))
            {
                if bone.parent_idx.is_none() {
                    bone.change_anchor(lerp(
                        Vector3::from(from.root()),
                        Vector3::from(to.root()),
                        progress,
                    ));
                }
                bone.change_rotation(lerp(Vector3::from(*a), Vector3::from(*b), progress));
            } else {
                bone.change_rotation(Vector3::default());
            }
        }
    }
}
