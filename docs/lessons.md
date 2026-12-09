# Bugs & lessons learned

[← Back to the README](../README.md#bugs--lessons-learned)

Click on a bug to see what changed in the code.

<!-- Pour chaque bug : une seule ligne « Lesson », directement en anglais : pourquoi ça cassait, puis ce que vous en retenez.
     Complétez aussi les « (to describe) ». Le propriétaire de chaque bug est dans le titre de la section.
     Les bugs ont été relevés dans l'historique Git : retirez ceux qui ne valent pas la peine, ajoutez ceux qui manquent.
     Questions pour vous aider :
     - Comment l'avez-vous remarqué (à l'écran, validation layers, VmRSS, println!) ?
     - Quel outil ou réflexe vous aurait fait gagner du temps ? -->

## Interface (nbacconn)

<details>
<summary><b>1.</b> The interface tears</summary>

- **What changed in the code:** one vertex buffer and one index buffer for the interface per frame in flight, instead of one shared by both frames.
- **Commit:** `492b0d9`. The commit says the bug was hard to reproduce: (to confirm: did it come back?)
- **Lesson:** <!-- TODO(nbacconn) --> ✍️

</details>

<details>
<summary><b>2.</b> Validation errors when closing, memory grows when the window is resized</summary>

- **What changed in the code:** (to describe)
- **Commits:** `18af601`, `6e559bf`, `9fbd04c`
- **Lesson:** <!-- TODO(nbacconn) --> ✍️

</details>

<details>
<summary><b>3.</b> The menu bar popups blink</summary>

- **What changed in the code:** a new structure for the menu bar (`MenuBar`, `Button`, `Popup`). (to describe)
- **Commits:** `897e861`, then `ba2d53c`
- **Lesson:** <!-- TODO(nbacconn) --> ✍️

</details>

<details>
<summary><b>4.</b> A docked window resizes itself while you use its fields</summary>

- **What changed in the code:** (to describe)
- **Commit:** `6d1c018`
- **Lesson:** <!-- TODO(nbacconn) --> ✍️

</details>

<details>
<summary><b>5.</b> Clicking a Reset button drags the window</summary>

- **What changed in the code:** `no_drag_on_item` after each field and button of the bone window.
- **Commit:** `648a3b7`
- **Lesson:** <!-- TODO(nbacconn) --> ✍️

</details>

<details>
<summary><b>6.</b> The bone search window always docks above the others</summary>

- **What changed in the code:** (to describe)
- **Commit:** `9fafa5c`
- **Lesson:** <!-- TODO(nbacconn) --> ✍️

</details>

## Model and animation (tcros)

<details>
<summary><b>7.</b> One model per bone instead of one shared cube</summary>

- **What changed in the code:** each bone had its own `ObjModel`; now one `BoxMesh` is drawn once per bone with its matrix.
- **Commits:** `77df97e`, `414843b`, `12b2a02`
- **Lesson:** <!-- TODO(tcros) --> ✍️

</details>

<details>
<summary><b>8.</b> The models are built along the wrong axis</summary>

- **What changed in the code:** the bones are now laid out along Y. (to describe: which axis was it before, Z like in Scop?)
- **Commit:** `50f5828`
- **Lesson:** <!-- TODO(tcros) --> ✍️

</details>

<details>
<summary><b>9.</b> `t_pose` does not hold</summary>

- **What changed in the code:** `t_pose.ron` set to `looping: true`. A one-shot clip with 1 keyframe has no segment: its duration is 0, so it ends at the first frame and `Body3D::update` switches to `idle`.
- **Commit:** `dd7886f`
- **Lesson:** <!-- TODO(tcros) --> ✍️

</details>

## Vulkan

The Vulkan bugs of this project (memory growing at each resize, synchronisation and validation fixes) come from the vulkanalia tutorial and were already met in Scop: see [Scop's lessons](https://github.com/ficeloo/scop/blob/main/docs/lessons.md). Commits: `8cbd189`, `b676c15`, `fe4dbb7`, `5cde1c7`, `bef8eb6`, `9cb98f9`.
