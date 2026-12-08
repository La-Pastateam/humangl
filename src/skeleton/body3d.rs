use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::animation::{self, Animate, Animator, load_clip_repo};
use crate::skeleton::load_skeleton::load_skeleton_repo;
use crate::skeleton::{self, load_skeleton};
use crate::skeleton::{Skeleton, bone::Bone};
use crate::utils::color::Rgba;
use crate::utils::math::{Vector3, vec3};

// ── Constants ─────────────────────────────────────────────────────────────────

const CLIP_REPO_PATH: &str = "resources/bodies/human/animations";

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
pub struct Body3D {
    label: String,
    skeleton: Skeleton,
    animation: Animator,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

impl Body3D {
    pub fn new(label: impl Into<String>, skeleton: Skeleton, animation: Animator) -> Self {
        Body3D {
            label: label.into(),
            skeleton,
            animation,
        }
    }

    pub fn woman(label: impl Into<String>) -> Result<Self> {
        let head_color = Rgba::new(50, 150, 50, 255);
        let torso_color = Rgba::new(50, 250, 50, 255);
        let arms_color = Rgba::new(100, 100, 255, 255);
        let legs_color = Rgba::new(250, 150, 000, 255);

        let mut bones: Vec<Bone> = vec![
            Bone::builder("Torso")
                .color(torso_color)
                .dimension(TORSO_DIM)
                .anchor(vec3(0.0, LEG_LENGTH, 0.0))
                .pivot(vec3(0.0, -0.5, 0.0))
                .build(),
            Bone::builder("Head")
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
        let animation = Animator::new(None, clips);

        Ok(Body3D {
            label: label.into(),
            skeleton,
            animation,
        })
    }

    pub fn load_bodies_repo(path: &Path) -> Result<HashMap<String, Self>> {
        let mut bodies = HashMap::new();

        let families: Vec<PathBuf> = fs::read_dir(path)
            .with_context(|| format!("Impossible d'ouvrir le dossier {:?}", path.display()))?
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect();

        for family in families {
            let anim_path = family.join("animations");
            let skeleton_path = family.join("skeletons");
            let clips = load_clip_repo(&anim_path)?;
            let skeletons = load_skeleton_repo(&skeleton_path)?;

            for (name, skeleton) in skeletons {
                let animation = Animator::new(None, clips.clone());
                let body = Body3D::new(name.clone(), skeleton, animation);

                bodies.insert(name, body);
            }
        }

        Ok(bodies)
    }
}

// ── Methods ─────────────────────────────────────────────────────────────────

impl Body3D {
    pub fn skeleton(&self) -> &Skeleton {
        &self.skeleton
    }

    pub fn skeleton_mut(&mut self) -> &mut Skeleton {
        &mut self.skeleton
    }

    pub fn label(&self) -> &String {
        &self.label
    }

    pub fn animation(&self) -> &Animator {
        &self.animation
    }

    pub fn rename(&mut self, new_label: String) {
        self.label = new_label;
    }

    pub fn mut_animation(&mut self) -> &mut Animator {
        &mut self.animation
    }
}

// ── Trait Implementations ─────────────────────────────────────────────────────────────────

impl Animate for Body3D {
    fn update(&mut self, dt: f32) {
        let time = self.animation.advance(dt);

        if let Some(clip) = self.animation.current_clip() {
            clip.apply_pose(time, &mut self.skeleton);
        }

        if self.animation.is_finished() {
            self.animation.change_to(Some("idle".into()));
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
        Bone::builder(format!("{name}UpperArm"))
            .parent(0)
            .color(color)
            .dimension(UPPERARM_DIM)
            .anchor(vec3(s * 0.5, 0.5, 0.0))
            .pivot(vec3(-s * 0.5, 0.5, 0.0))
            .build(),
        Bone::builder(format!("{name}ForeArm"))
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
        Bone::builder(format!("{name}Thigh"))
            .parent(0)
            .color(color)
            .dimension(THIGH_DIM)
            .anchor(vec3(s * 0.25, -0.5, 0.0))
            .pivot(vec3(0.0, 0.5, 0.0))
            .build(),
        Bone::builder(format!("{name}LowerLeg"))
            .parent(first_id)
            .color(color)
            .dimension(LOWERLEG_DIM)
            .anchor(vec3(0.0, -0.5, 0.0))
            .pivot(vec3(0.0, 0.5, 0.0))
            .build(),
    ]
}
