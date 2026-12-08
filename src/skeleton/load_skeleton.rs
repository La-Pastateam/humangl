use anyhow::{Context, Result, bail};
use std::fmt::format;
use std::path::{Path, PathBuf};
use std::{collections::HashMap, fs};

use crate::skeleton::{self, Skeleton};

pub fn load_skeleton(path: &Path) -> Result<Skeleton> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("Impossible de lire {:?}", path.display()))?;

    let skeleton: Skeleton = ron::from_str(&text)
        .with_context(|| format!("Fichier du squelette invalide : {:?}", path.display()))?;

    skeleton.validate().with_context(|| {
        format!(
            "Condition(s) invalide lors de la formation du squelette : {:?}",
            path.display()
        )
    })?;

    Ok(skeleton)
}
/* A faire plus tard, apres les tests load_skeleton
* Autre question : est-ce intéressant d'aboir le load_skeelton ici plutot que dans un autre fichier
* ? De plus, j'ai l'impression qu'il load à la fois les skeleton et qui crée les bodies, il faut
* probablement les séparer en 2 non ? Pourtant les 2 semblent indissociable
* */
pub fn load_skeleton_repo(path: &Path) -> Result<HashMap<String, Skeleton>> {
    let mut skeletons = HashMap::new();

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
        let skeleton = load_skeleton(&path)?;
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .with_context(|| format!("Nom de fichier invalide {:?}", path.display()))?;

        skeletons.insert(stem.into(), skeleton);
    }

    Ok(skeletons)
}
