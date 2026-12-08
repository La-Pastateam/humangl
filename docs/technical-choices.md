# Technical choices

[← Back to the README](../README.md#technical-choices)

<!-- Une ligne de tableau par choix : remplacez les … des colonnes « Problem » et « Alternative not kept, and why »,
     directement en anglais, UNE phrase courte par case. La colonne « Who » dit qui remplit la ligne.
     Questions pour vous aider :

     tcros
     1. Un seul cube : que faisait la première version (un ObjModel par os, commit 77df97e) ? Alternative : 10 maillages ?
     2. Anchor et pivot en fraction : que se passe-t-il au changement de taille si l'anchor est en unités ?
     3. Push constants : pourquoi pas un uniform buffer par os ? (64 + 4 octets, la limite garantie par Vulkan est 128)
     4. Un secondary command buffer par os : qu'est-ce que ça apporte avec 10 os ? Alternative : tout dans le primaire ?
     5. RON dans un dossier : ajouter une animation sans recompiler. Alternatives : JSON, code Rust, glTF ?
     6. Angles d'Euler interpolés linéairement : le gimbal lock vous a-t-il gêné ? Alternative : quaternions + slerp, easing ?

     nbacconn
     7. Pile recalculée à chaque frame : coût pour 10 os ? Alternative : mettre en cache tant que rien ne bouge ?
     8. Renderer ImGui maison : alternatives (crate imgui-rs-vulkan-renderer, egui) et pourquoi pas ?
     9. Actions appliquées après les fenêtres : quel problème avec le borrow checker sur `app` ?
     10. Docking maison : pourquoi pas la branche docking de Dear ImGui ?
     11. Podman : pourquoi pas Docker, ou installer les paquets à la main ?

     Fichiers à relire : src/model/, src/matrix_stack.rs, src/app/render.rs, src/app/draw.rs, src/animation/, src/ui/, podman/ -->

| # | Choice (in the code) | Who | Problem | Alternative not kept, and why |
| --- | --- | --- | --- | --- |
| 1 | **One 1×1×1 cube for every bone**: `BoxMesh` is loaded once; each bone is drawn with its own matrix (commit `77df97e`) | tcros | … | … |
| 2 | **Anchor and pivot as fractions of the size** (−0.5 to 0.5): the anchor is multiplied by the parent's dimension in `Bone::transform` | tcros | … | … |
| 3 | **Model matrix and colour in push constants**: 64 bytes for the vertex stage, 4 bytes at offset 64 for the fragment stage | tcros | … | … |
| 4 | **One secondary command buffer per bone**, recorded at every frame, plus one for the interface | tcros | … | … |
| 5 | **Animations in `.ron` files**, all loaded from `resources/bodies/<family>/animations/` at start (`load_clip_repo`) and shared by the bodies of the family | tcros | … | … |
| 6 | **Euler angles (X, then Y, then Z), interpolated linearly** (`lerp`), no easing | tcros | … | … |
| 7 | **World matrices computed again at every frame**, by a depth-first visit with the matrix stack (`world_matrices`) | nbacconn | … | … |
| 8 | **Our own Dear ImGui renderer on Vulkan**: pipeline, font texture, buffers and shaders in `src/ui/setup.rs` | nbacconn | … | … |
| 9 | **Interface actions applied after the windows are drawn** (`PendingTilingChanges`, `apply_frame_actions`) | nbacconn | … | … |
| 10 | **Our own docking**: 2 zones, left and right, 20 % of the width (`tiling.rs`) | nbacconn | … | … |
| 11 | **Build and run in a Podman container** (`podman/`) | nbacconn | … | … |
| 12 | **Skeletons in `.ron` files, read with `serde`**: the parent is given by its position (`parent_idx`), the interface changes go in overrides (`Option`), and `validate` checks the file at load | tcros | … | … |
