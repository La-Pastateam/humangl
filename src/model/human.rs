use anyhow::Result;
use std::path::Path;

use crate::animation::{Animate, AnimationClip, Animator, KeyFrame, load_clip_repo};
use crate::model::bone::Bone;
use crate::model::{Skeleton, skeleton};
use crate::utils::color::Rgba;
use crate::utils::math::{Vector3, lerp, vec3};

// ── Constants ─────────────────────────────────────────────────────────────────

const CLIP_REPO_PATH: &str = "resources/animation/human/";

const HEAD_DIM: Vector3 = vec3(16.0, 20.0, 18.5);

const TORSO_DIM: Vector3 = vec3(34.0, 52.0, 21.0);

const UPPERARM_DIM: Vector3 = vec3(9.0, 28.0, 9.0);
const FOREARM_DIM: Vector3 = vec3(7.5, 25.0, 7.5);

const THIGH_DIM: Vector3 = vec3(14.5, 42.0, 15.5);
const LOWERLEG_DIM: Vector3 = vec3(10.5, 42.0, 11.0);
const LEG_LENGTH: f32 = THIGH_DIM.y + LOWERLEG_DIM.y;

// ── Side ─────────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
}

impl Side {
    const fn sign(self) -> f32 {
        match self {
            Side::Left => -1.0,
            Side::Right => 1.0,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Side::Left => "Left",
            Side::Right => "Right",
        }
    }
}

// ── Human ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct Human {
    label: String,
    skeleton: Skeleton,
    animation: Animator,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

impl Human {
    pub fn woman(label: impl Into<String>) -> Result<Self> {
        let head_color = Rgba::new(50, 150, 50, 255);
        let torso_color = Rgba::new(50, 250, 50, 255);
        let arms_color = Rgba::new(100, 100, 255, 255);
        let legs_color = Rgba::new(250, 150, 000, 255);

        let mut bones: Vec<Bone> = vec![
            Bone::builder("Torso", 0)
                .color(torso_color)
                .dimension(TORSO_DIM)
                .anchor(vec3(0.0, LEG_LENGTH, 0.0))
                .pivot(vec3(0.0, -0.5, 0.0))
                .build(),
            Bone::builder("Head", 1)
                .color(head_color)
                .parent(0)
                .dimension(HEAD_DIM)
                .anchor(vec3(0.0, 0.5, 0.0))
                .pivot(vec3(0.0, -0.5, 0.0))
                .build(),
        ];

        bones.extend(arm(Side::Left, 2, arms_color));
        bones.extend(arm(Side::Right, 4, arms_color));
        bones.extend(leg(Side::Left, 6, legs_color));
        bones.extend(leg(Side::Right, 8, legs_color));

        let skeleton = Skeleton::from_bones(bones);
        //INFO: Ici pour optimiser il faudrait sortir le loading des clips (cas ou il y a plusieurs
        //humain => Pas besoin de reload les animations des humain)
        let clips = load_clip_repo(Path::new(CLIP_REPO_PATH))?;
        let animation = Animator::new(Some(String::from("walk")), clips);

        Ok(Human {
            label: label.into(),
            skeleton,
            animation,
        })
    }
}

// ── Methods ─────────────────────────────────────────────────────────────────

impl Human {
    pub fn skeleton(&self) -> &Skeleton {
        &self.skeleton
    }

    pub fn skeleton_mut(&mut self) -> &mut Skeleton {
        &mut self.skeleton
    }

    pub fn label(&self) -> &String {
        &self.label
    }

    pub fn rename(&mut self, new_label: String) {
        self.label = new_label;
    }
}

// ── Trait Implementations ─────────────────────────────────────────────────────────────────

impl Animate for Human {
    fn update(&mut self, dt: f32) {
        let clip;

        let time = self.animation.advance(dt);
        if let Some(state) = self.animation.current() {
            clip = &self.animation.clips()[state];
        } else {
            return;
        }

        let looping = clip.looping();
        let keyframes = clip.keyframes();
        let kf_len = keyframes.len();

        let bones = self.skeleton.bones_mut();

        let i = clip.ends().partition_point(|&end| end <= time);

        let start = clip.ends()[i] - keyframes[i].duration();
        let progress = (time - start) / (keyframes[i].duration());

        for bone in bones {
            if let (Some(curr), Some(next)) = (
                keyframes[i].bones().get(bone.label()),
                keyframes[(i + 1) % kf_len].bones().get(bone.label()),
            ) {
                bone.change_rotation(lerp(
                    vec3(curr[0], curr[1], curr[2]),
                    vec3(next[0], next[1], next[2]),
                    progress,
                ));
            }
        }
    }

    fn skeleton(&self) -> &Skeleton {
        &self.skeleton
    }
}

// ── Helper ─────────────────────────────────────────────────────────────────

//TODO: Appliquer les anchor relatif à leur parent
fn arm(side: Side, first_id: usize, color: Rgba) -> [Bone; 2] {
    let s = side.sign();
    let name = side.name();

    [
        Bone::builder(format!("{name}UpperArm"), first_id)
            .parent(0)
            .color(color)
            .dimension(UPPERARM_DIM)
            .anchor(vec3(s * 0.5, 0.5, 0.0))
            .pivot(vec3(-s * 0.5, 0.5, 0.0))
            .build(),
        Bone::builder(format!("{name}ForeArm"), first_id + 1)
            .parent(first_id)
            .color(color)
            .dimension(FOREARM_DIM)
            .anchor(vec3(0.0, -0.5, 0.0))
            .pivot(vec3(0.0, 0.5, 0.0))
            .build(),
    ]
}
fn leg(side: Side, first_id: usize, color: Rgba) -> [Bone; 2] {
    let s = side.sign();
    let name = side.name();
    [
        Bone::builder(format!("{name}Thigh"), first_id)
            .parent(0)
            .color(color)
            .dimension(THIGH_DIM)
            .anchor(vec3(s * 0.25, -0.5, 0.0))
            .pivot(vec3(0.0, 0.5, 0.0))
            .build(),
        Bone::builder(format!("{name}LowerLeg"), first_id + 1)
            .parent(first_id)
            .color(color)
            .dimension(LOWERLEG_DIM)
            .anchor(vec3(0.0, -0.5, 0.0))
            .pivot(vec3(0.0, 0.5, 0.0))
            .build(),
    ]
}
