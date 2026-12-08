use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::collections::HashSet;

use crate::matrix_stack::MatrixStack;
use crate::skeleton::bone::Bone;
use crate::utils::math::Matrix4;

#[derive(Debug, Deserialize, Clone)]
pub struct Skeleton {
    bones: Vec<Bone>,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

impl Skeleton {
    pub fn new() -> Self {
        Skeleton { bones: Vec::new() }
    }

    pub fn from_bones(bones: Vec<Bone>) -> Self {
        Skeleton { bones }
    }
}

// ── Methods ─────────────────────────────────────────────────────────────────

impl Skeleton {
    pub fn bones(&self) -> &[Bone] {
        &self.bones
    }

    pub fn bones_mut(&mut self) -> &mut [Bone] {
        &mut self.bones
    }

    pub fn add_bone(mut self, bone: Bone) -> Self {
        self.bones.push(bone);
        self
    }

    pub fn children(&self, parent_idx: usize) -> impl Iterator<Item = (usize, &Bone)> {
        self.bones
            .iter()
            .enumerate()
            .filter(move |&(_, bone)| bone.parent_idx == Some(parent_idx))
    }

    pub fn reset_bones(&mut self) {
        for bone in self.bones_mut() {
            bone.reset();
        }
    }

    pub fn validate(&self) -> Result<()> {
        let mut verif_label = HashSet::new();
        for (idx, bone) in self.bones.iter().enumerate() {
            ensure!(
                bone.parent_idx.is_none_or(|parent_idx| parent_idx < idx),
                "Os « {} » (indice {}) : son parent (indice {:?}) doit avoir une indice inférieur au sien",
                bone.label(),
                idx,
                bone.parent_idx,
            );
            ensure!(
                verif_label.insert(bone.label()),
                "Os « {} » (indice {}) : deux os ne peuvent pas partager le même label",
                bone.label(),
                idx
            );
        }
        Ok(())
    }

    fn visit(
        &self,
        idx: usize,
        bone: &Bone,
        parent: Option<&Bone>,
        stack: &mut MatrixStack,
        result: &mut [Matrix4],
    ) {
        stack.push(bone.transform(parent));
        result[idx] = *stack.top();

        self.children(idx)
            .for_each(|(child_idx, child)| self.visit(child_idx, child, Some(bone), stack, result));
        stack.pop();
    }

    pub fn world_matrices(&self) -> Vec<Matrix4> {
        let mut stack = MatrixStack::new();
        let mut result: Vec<Matrix4> = vec![Matrix4::identity(); self.bones.len()];

        for (idx, bone) in self.bones().iter().enumerate() {
            if bone.parent_idx.is_none() {
                self.visit(idx, bone, None, &mut stack, &mut result);
            }
        }

        result
    }
}
