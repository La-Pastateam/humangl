use anyhow::{Context, Result};
use std::fs;

use crate::animation::AnimationClip;

pub fn load_clip(path: &str) -> Result<AnimationClip> {
    let text = fs::read_to_string(path).with_context(|| format!("Impossible de lire {path}"))?;

    let clip =
        ron::from_str(&text).with_context(|| format!("Fichier d'animation invalide : {path}"))?;

    Ok(clip)
}
