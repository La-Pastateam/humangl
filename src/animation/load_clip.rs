use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::{collections::HashMap, fs};

use crate::animation::{AnimationClip, KeyFrame};

pub fn load_clip(path: &Path) -> Result<AnimationClip> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("Impossible de lire {:?}", path.display()))?;

    let mut clip: AnimationClip = ron::from_str(&text)
        .with_context(|| format!("Fichier d'animation invalide : {:?}", path.display()))?;

    let ends: Vec<f32> = clip
        .keyframes()
        .iter()
        .map(KeyFrame::duration)
        .scan(0.0, |total, s| {
            *total += s;
            Some(*total)
        })
        .collect();

    clip.change_ends(ends);

    Ok(clip)
}

pub fn load_clip_repo(path: &Path) -> Result<HashMap<String, AnimationClip>> {
    let mut clips = HashMap::new();
    let files: Vec<PathBuf> = fs::read_dir(path)
        .with_context(|| format!("Impossible d'ouvrir le dossier {:?}", path.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("ron"))
        })
        .collect();

    for path in files {
        let clip = load_clip(&path)?;

        if clips.contains_key(clip.name()) {
            bail!(
                "Deux animations s'appellent « {:?} » (doublon dans {:?})",
                clip.name(),
                path.display(),
            )
        }

        clips.insert(clip.name().into(), clip);
    }

    Ok(clips)
}
