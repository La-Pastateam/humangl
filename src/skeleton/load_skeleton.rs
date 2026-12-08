use anyhow::{Context, Result, bail};
use std::fmt::format;
use std::path::{Path, PathBuf};
use std::{collections::HashMap, fs};

use crate::skeleton::Skeleton;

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
pub fn load_skeleton_repo(path: &Path) -> Result<HashMap<String, Body3D>> {
    let mut bodies: HashMap::new();

    let files : Vec<PathBuf> = fs::read_dir(path)
        .with_context(|| format!("Impossible d'ouvrir le dossier {:?}", path.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    is_some_and(|ext| ext.eq_ignore_ascii_case("ron"))
        })
        .collect();

    for path in files {
        let skeleton = load_skeleton(&path)?;

        // Question ici : Pour load les animations lié au skeleton : 2 options :
//          1. Avoir le meme nom de dossier pour l'animation et pour le skeleton, parser le skeleton
//             puis retrouver le dossier animations -> Inconvénient : 1 dossier anim par skeleton
//          2. Avoir un Label décrivant le type de skeleton (expl: Human) -> Inconvénient : Il faut
//             le marquer dans le fichier skeleton, pas sur que cela soit sa place. (mettre label à
//             none ?)
//          On penche plutot pour l'option 2.
        let clips = load_clip_repo(Path::new(skeleton.label));
        let animation = Animator::new(None, clips);
        let body = Body3D::new(skeleton, animation);
        bodies.insert(body.name().into(), body);
    }

    Ok(bodies)
}

// A mettre dans la structure Body3D (anciennement Human) et renommer Body3D::new();
pub fn load_body(path: &Path) -> Result<Body3D> {
    let mut body =
}*/
