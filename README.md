*This project has been created as part of the 42 curriculum by tcros and nbacconn.*

<!-- GUIDE DE RÉDACTION (à supprimer quand tout est écrit)
Quelques conseils, pas des règles : vous avez le dernier mot sur votre README.

- Claude a posé la structure, les schémas et les faits tirés du code. Les explications sont à vous,
  aux emplacements TODO(tcros) et TODO(nbacconn) (grep -rn "TODO(tcros)" README.md docs/).
- Les questions des TODO sont des pistes. Une réponse simple et juste en anglais suffit ;
  la taille indiquée est une estimation. Le style se relira à la fin, avec Claude si vous voulez.
- Si le temps manque, commencez par « HumanGL in 5 minutes » : c'est la partie la plus lue.
  Ensuite docs/how-it-works.md, puis le reste.
- Ce qui aide à rendre le texte digeste : des paragraphes courts, la voix active, le pourquoi
  avant le comment, un exemple concret (« LeftForeArm follows LeftUpperArm »).
- La partie « in 5 minutes » vise quelqu'un qui n'a jamais fait de 3D ; docs/ vise un dev.
- Captures : interface.png et limb_*.png seront à refaire après les derniers réglages de l'interface
  (méthode dans docs/images/README.md, ou demandez à Claude).
-->

<div align="center">

<img src="docs/images/banner.svg" alt="HumanGL" width="900">

**A home-made skeletal animation, with our own matrix stack, on the Vulkan API with Rust**

[![Rust](https://img.shields.io/badge/Rust-edition%202024-orange?logo=rust)](https://rust-lang.org/)
[![Vulkan](https://img.shields.io/badge/API-Vulkan-AC162C?logo=vulkan)](https://vulkan.org/)
[![Dear ImGui](https://img.shields.io/badge/UI-Dear%20ImGui-2b2b2b)](https://github.com/ocornut/imgui)
[![42](https://img.shields.io/badge/42-graphics%20branch-000000)](https://www.42network.org/)

</div>

HumanGL was made as part of the HumanGL project of [42](https://42.fr/), a programming school. It is a skeletal animation of a human, built with our own matrix stack.

> [!TIP]
> **How to read this README**
>
> - **In 5 minutes, no 3D knowledge needed:** [HumanGL in 5 minutes](#humangl-in-5-minutes), then [Instructions](#instructions).
> - **In depth:** [Technical overview](#technical-overview): how the code works, the math, our choices and the bugs we met.

## Table of contents

- [HumanGL in 5 minutes](#humangl-in-5-minutes): what it is, and its 4 key points
- [Instructions](#instructions): quick start, controls, prerequisites
- [Features](#features): core, more features, extras, in progress
- [Technical overview](#technical-overview)
  - [Built on Scop and the vulkanalia tutorial](#built-on-scop-and-the-vulkanalia-tutorial)
  - [How it works](docs/how-it-works.md)
  - [The math behind HumanGL](docs/math.md)
  - [Technical choices](docs/technical-choices.md)
  - [Bugs & lessons learned](docs/lessons.md)
  - [Project structure](#project-structure)
  - [Known limitations / future work](#known-limitations--future-work)
- [Why this README](#why-this-readme)
- [Resources](#resources): references, AI usage

****

## HumanGL in 5 minutes

> [!NOTE]
> ⏱️ **HumanGL in 5 minutes.** No 3D knowledge needed: every technical word is in [Words to know](#words-to-know).

### What is HumanGL

<!-- TODO(tcros) · 4-5 lines
     - Quel est le but du projet ? (modèle hiérarchique et matrix stack faite maison)
     - Que voit-on à l'écran quand on lance HumanGL ?
     - Pourquoi refaire sa propre matrix stack ? (depuis OpenGL 3.0, glRotate, glPushMatrix… sont dépréciés)
     - Pourquoi Vulkan plutôt qu'OpenGL, et pourquoi ça ne change rien au cœur du projet
       (la matrix stack et les transformations sont les nôtres) ? Lien avec Scop (même base de code).
     Le contexte 42 est déjà donné en haut : ne parle ni du sujet ni de la soutenance. -->
✍️

### What you see

| Stay put (`idle`) | Walk | Jump |
| :---: | :---: | :---: |
| <img src="docs/images/idle.png" alt="The human standing still" width="260"> | <img src="docs/images/walk.webp" alt="The human walking" width="260"> | <img src="docs/images/jump.webp" alt="The human jumping: it crouches, leaves the ground with its arms up, then lands" width="260"> |

Every part of the body is the same cube, with its own size, colour and matrix. The interface is shown in [Instructions](#the-interface).

### How it works, in 6 steps

<p align="center">
  <img src="docs/diagrams/six-steps.svg" alt="HumanGL in 6 steps: once at start, send one cube to the GPU, build the human, load the animations; then every frame: pose the bones, run the matrix stack, draw the cube once per bone and the interface on top" width="860">
</p>

The top row runs once, the bottom row many times per second. Each box is explained by one of the 4 parts below.

### The 4 key points

Four points sum up HumanGL. Each one has its own part below.

| Point | Where to see it | Where in the code |
| --- | --- | --- |
| [1. The movement patterns: walk, jump, stay put, and more](#1-the-movement-patterns) | **Animations → Load animation**, then click a name | `src/animation/`, `resources/animation/human/*.ron` |
| [2. Changing the size of a limb, in the code or at runtime](#2-changing-the-size-of-a-limb) | **Bones → Search bone**, click a bone, change **Dimension** | `src/ui/windows.rs`, `src/model/human.rs` (constants `*_DIM`) |
| [3. The drawing function: one call per body part](#3-the-drawing-function) | `App::draw`, called once per bone | `src/app/draw.rs`, `src/app/render.rs` |
| [4. The hierarchical model and the matrix stack](#4-the-hierarchical-model-and-the-matrix-stack) | the two figures of part 4 | `src/model/skeleton.rs`, `src/matrix_stack.rs`, `src/model/bone.rs` |

#### 1. The movement patterns

The subject asks for 3 moves: walk, jump and stay put. HumanGL has 8, each in its own file in `resources/animation/human/`:

| Animation | Keyframes | Duration | Loops? |
| --- | ---: | ---: | :---: |
| `idle` (stay put) | 16 | 3.20 s | yes |
| `walk` | 16 | 1.00 s | yes |
| `jump` | 11 | 1.64 s | no: goes back to `idle` at the end |
| `t_pose` | 1 | | yes |
| `six_seven` | 16 | 0.90 s | yes |
| `fortnite_dance` | 16 | 0.80 s | yes |
| `orange_justice` | 64 | 1.60 s | yes |
| `default_dance` | 160 | 6.40 s | yes |

<!-- TODO(tcros) · 3-4 lines
     - Qu'est-ce qu'une keyframe ? Que contient-elle (rotation de chaque os, `root`, `duration`) ?
     - Entre deux keyframes, que fait le programme (interpolation) ? Pourquoi c'est fluide ?
     - Comment le corps entier se déplace-t-il pendant le saut (`root`) ? -->
✍️

<p align="center">
  <img src="docs/images/dance.webp" alt="The human dancing orange_justice" width="360"><br>
  <sub><code>orange_justice</code>, one of the 5 extra moves</sub>
</p>

#### 2. Changing the size of a limb

At runtime: **Bones → Search bone**, click a bone, then change **Dimension X / Y / Z**. **Reset** puts the size back, and **Bones → Reset bones** resets every bone (size and colour). In the code: the constants `HEAD_DIM`, `TORSO_DIM`, `UPPERARM_DIM`, `FOREARM_DIM`, `THIGH_DIM` and `LOWERLEG_DIM` of `src/model/human.rs`.

<!-- TODO(nbacconn) · 2 lines
     - Quand on tape une valeur dans la fenêtre, quelle donnée de l'os change ? Quand est-ce que l'image se met à jour ? -->
✍️

<!-- TODO(tcros) · 2-3 lines
     - Quand un membre change de taille, ceux qui y sont attachés se replacent seuls.
       Pourquoi l'avant-bras reste-t-il collé au bras quand le bras grandit ?
     - Indice : l'anchor de l'enfant est donné en fraction de la taille du parent (`Bone::transform`). -->
✍️

| Before: `LeftUpperArm` is 28 long | After: 50 long, the forearm follows |
| :---: | :---: |
| <img src="docs/images/limb_before.png" alt="Bone window of LeftUpperArm, Y = 28" width="400"> | <img src="docs/images/limb_after.png" alt="Bone window of LeftUpperArm, Y = 50: the arm is longer and the forearm hangs lower" width="400"> |

#### 3. The drawing function

One rule shapes the drawing: *each body part is drawn by one and only one function call, which draws a 1×1×1 shape at the origin of the current matrix.* In HumanGL, this function is `App::draw` (`src/app/draw.rs`). It is called once per bone, so 10 times per frame:

```rust
// src/app/render.rs, update_secondary_command_buffer(): once for each bone
let bone = &self.human.skeleton().bones()[model_index];
let transform = world[model_index]                 // the bone's matrix, from the matrix stack
    * Mat4::from_scale(bone.dimension)             // the 1×1×1 cube gets the bone's size
    * Mat4::from_translation(-bone.pivot);         // the joint goes to the origin
self.draw(command_buffer, &transform, &bone.color);
```

```rust
// src/app/draw.rs: send the matrix and the colour, then draw the cube (36 indices, 12 triangles)
self.device.cmd_push_constants(command_buffer, layout, vk::ShaderStageFlags::VERTEX, 0, transform_bytes);
self.device.cmd_push_constants(command_buffer, layout, vk::ShaderStageFlags::FRAGMENT, 64, color_bytes);
self.device.cmd_draw_indexed(command_buffer, self.data.indices.len() as u32, 1, 0, 0, 0);
```

<!-- TODO(tcros) · 3-4 lines
     - Pourquoi un seul cube 1×1×1 sur le GPU, et pas 10 objets ?
     - Que font `from_scale(dimension)` et `from_translation(-pivot)`, et pourquoi dans cet ordre ?
     - Qu'est-ce qu'un push constant, en une phrase simple ? -->
✍️

#### 4. The hierarchical model and the matrix stack

**The hierarchy.** The human has 10 bones. Each bone except the Torso has a parent:

<p align="center">
  <img src="docs/diagrams/skeleton.svg" alt="The 10 bones: Torso is the root; Head, both upper arms and both thighs are its children; each forearm is the child of its upper arm, each lower leg the child of its thigh" width="860">
</p>

<!-- TODO(tcros) · 2-3 lines
     - Pourquoi le Torso est-il la racine ?
     - Si le Torso tourne, tous les membres suivent ; si le bras tourne, seul l'avant-bras suit.
       Comment la hiérarchie donne-t-elle ce comportement ? -->
✍️

**The matrix stack.** To compute where each bone is, we visit the tree from the Torso, and a stack of matrices remembers the parents:

<p align="center">
  <img src="docs/diagrams/matrix-stack.svg" alt="The matrix stack during the visit: push(Torso), push(LeftUpperArm), push(LeftForeArm), then two pops back to the Torso, then push(RightUpperArm)" width="860">
</p>

<!-- TODO(nbacconn) · 3-4 lines
     - Que fait `push` ? Que fait `pop` ? Pourquoi le bas de la pile est-il toujours la matrice identité ?
     - Pourquoi a-t-on besoin d'un `pop` après les enfants d'un os (étape 4 du schéma) ?
     - Différence avec le glPushMatrix d'OpenGL : ici `push(M)` empile directement top·M. -->
✍️

### Words to know

<!-- Une ligne par mot, en anglais, pour quelqu'un qui n'a jamais fait de 3D. -->

| Word | Meaning |
| --- | --- |
| **Bone** | <!-- TODO(tcros) --> ✍️ |
| **Skeleton** | <!-- TODO(tcros) : un os racine, des parents, des enfants --> ✍️ |
| **Anchor** | <!-- TODO(tcros) : où l'os s'accroche sur son parent --> ✍️ |
| **Pivot** | <!-- TODO(tcros) : le point autour duquel l'os tourne (l'articulation) --> ✍️ |
| **Matrix** | <!-- TODO(nbacconn) --> ✍️ |
| **Matrix stack** | <!-- TODO(nbacconn) --> ✍️ |
| **Keyframe** | <!-- TODO(nbacconn) : une pose (rotation de chaque os) et le temps pour aller à la suivante --> ✍️ |
| **Interpolation** | <!-- TODO(nbacconn) : la pose entre deux keyframes --> ✍️ |

GPU, Vulkan, frame, shader: see the [Words to know of Scop](https://github.com/ficeloo/scop#words-to-know).

****

## Instructions

### Quick start

```sh
make          # build the image (first time only), the shaders and HumanGL in a Podman container, then run it
```

The first `make` builds the `rust-vulkan-env` image (a few minutes). HumanGL opens a 1024×768 window with the human in its rest pose. Choose a move in **Animations → Load animation**. `I` hides the interface, `Escape` quits.

<!-- TODO(nbacconn) · 2 lines
     - Pourquoi Podman ? Quel problème ça règle sur une machine sans droits root, comme celles de l'école (paquets Vulkan, glslc) ? -->
✍️

### Controls

| Input | Action |
| --- | --- |
| Right mouse button + drag | Turn the camera around the human. The camera keeps turning a little after you let go, then slows down. |
| `I` | Show / hide the interface |
| `Escape` | Quit (closing the window also quits) |

Keys are read by their **physical position**, named after a QWERTY layout. They are ignored while you type in a text field of the interface.

### The interface

| Menu | Entry | What it does |
| --- | --- | --- |
| **Bones** | Search bone | Opens a list of the 10 bones, with a search field. Click a bone to open its window. |
| | Reset bones | Puts back the size and colour of every bone |
| **Animations** | Load animation | Opens the list of animations, with a search field. Click a name to play it; **Stop animation** freezes the current pose. |

A **bone window** has 2 parts, each with its own **Reset** button:

- **Dimension:** X, Y and Z of the bone (the torso is 34 × 52 × 21).
- **Color:** R, G, B and A from 0 to 255, and a coloured button that opens a colour picker.

Drag a window against the left or right edge of the screen: it docks in a column (20 % of the width). Drag it away to undock it. The layout of the windows is saved in `imgui.ini`.

<p align="center">
  <img src="docs/images/interface.png" alt="The interface: the menu bar at the top, the animation list docked on the left, the window of LeftUpperArm docked on the right" width="720"><br>
  <sub>The menu bar, the animation list docked on the left, and the window of <code>LeftUpperArm</code> docked on the right</sub>
</p>

### Prerequisites

| What | Required? | Notes |
| --- | --- | --- |
| Podman | Yes, for `make` | The image `rust-vulkan-env` (from `rust:latest`) contains Rust, the Vulkan loader, the validation layers, `glslc` and the X11 / Wayland libraries. |
| A GPU with a Vulkan driver, reachable through `/dev/dri` | Yes | Passed to the container with `--device /dev/dri`. |
| A Wayland or X11 session | Yes | `podman/run.sh` detects it and shares the display with the container. |
| A terminal | Yes | The container runs with `-it`. |

<details>
<summary><b>Without Podman</b></summary>

With Rust (edition 2024, so 1.85 or newer), the Vulkan loader and `glslc` installed on the machine:

```sh
cd shaders && ./compile.sh && cd ..   # glslc from /usr/bin, or else from ~/.local/bin
cargo run --release
```

Run it from the repository root: the paths to `resources/` are relative.

</details>

<details>
<summary><b>All Makefile rules</b></summary>

All rules accept `MODE=dev` (default) or `MODE=release`. The build, run, test and lint rules run inside the Podman container.

| Rule | What it does |
| --- | --- |
| `make` / `make all` / `make humangl` | Compiles the shaders and the project, then runs HumanGL. |
| `make build` | Compiles the shaders and the project, without running it. |
| `make compile-shaders` | Runs `shaders/compile.sh` only. |
| `make run` | `cargo run`. |
| `make test` | `cargo test`. |
| `make clippy` | `cargo clippy` with warnings treated as errors. |
| `make fix` | `cargo clippy --fix` after a `[y/N]` confirmation. |
| `make image` | Builds the Podman image from `podman/Containerfile`. |
| `make image-clean` | Removes the Podman image. |
| `make help` | Prints the list of rules. |
| `make clean` | `cargo clean`, run on the host. |
| `make fclean` | `clean` + `image-clean` + removes `humangl` and `imgui.ini`. |
| `make re` | `fclean` then `all`. |

<!-- TODO(nbacconn) : à vérifier avant la fin du projet, puis supprimer ce commentaire.
     - `make` affiche « Copie de l'exécutable humangl à la racine… » mais aucune règle ne copie le binaire.
       On corrige le Makefile, ou on retire le message ?
     - `make clean` lance `cargo clean` sur la machine, pas dans Podman (alors que `make help` dit « via Podman »).
       Sans cargo installé, `make fclean` échoue avant de supprimer l'image.
     - `all` est défini deux fois (lignes `ifeq` puis `all: $(EXEC)`). -->

</details>

****

## Features

### Core features

- **10 body parts, articulated with our own matrix stack:** head, torso, 2 upper arms, 2 forearms, 2 thighs, 2 lower legs. When the torso turns, everything follows; when an upper arm turns, only its forearm follows.
- **One draw call per body part:** each part is the same 1×1×1 cube, drawn by `App::draw` with the part's matrix.
- **Walk, jump and stay put:** `walk`, `jump` and `idle`.
- **Limb sizes easy to change:** at runtime in the bone windows, or in the code with the `*_DIM` constants. The other parts reposition themselves.
- **Home-made math:** vectors, 4×4 matrices, rotations, perspective and look-at in `src/utils/math.rs`, no math crate.

### More features

- **Other move patterns:** `six_seven`, `fortnite_dance`, `orange_justice`, `default_dance` and `t_pose`.
- **A graphical interface to change each body part:** size and colour of every bone, with a reset per field, per bone, or for all bones.

### Extras

<details>
<summary><b>Smaller features that make HumanGL easier to use</b></summary>

- **Animations in files:** every `.ron` file of `resources/animation/human/` is loaded at start. A new move needs no new code.
- **Smooth moves:** the pose between two keyframes is interpolated, so the moves stay smooth at any frame rate.
- **The whole body moves:** a keyframe can move the torso (`root`), so the human really leaves the ground when it jumps.
- **Looping or one-shot animations:** a one-shot animation (`jump`) goes back to `idle` when it ends.
- **Search fields:** in the bone list and in the animation list.
- **Window docking:** the interface windows dock to the left or right side of the screen.
- **Orbit camera with inertia:** right click and drag to turn around the human.
- **Hide the interface (`I`):** for a clean view of the human.
- **Window resize and minimisation:** the swapchain is recreated at each resize, and rendering pauses while the window is minimised.
- **Podman container:** the same build environment on every computer.

</details>

### In progress

<!-- À compléter quand c'est fini, puis déplacer chaque ligne dans More features ou Extras. -->

- **Skeleton from a file:** build the skeleton from a file instead of the code, to load other skeletons than the human. <!-- TODO(tcros) : 1-2 lines quand c'est fini : format du fichier, où il se trouve, ce qu'il permet. -->
- **Interface tweaks.** <!-- TODO(nbacconn) : liste les réglages faits, ou supprime la ligne. -->

****

## Technical overview

> [!NOTE]
> This part follows the code, file by file. It uses the words of [Words to know](#words-to-know) and the names from the code (`written like this`).

### Built on Scop and the vulkanalia tutorial

HumanGL starts from tcros's Scop, itself built on the [Vulkan Tutorial (Rust) by Kyle Mayes](https://kylemayes.github.io/vulkanalia/). The table below shows where each part comes from.

| Part of the project | Origin | Files |
| --- | --- | --- |
| Window and event loop (`winit`, updated to 0.30) | Tutorial, then Scop | `src/main.rs` |
| Vulkan setup: instance, device, swapchain, render pass, pipeline, command buffers, synchronisation | Tutorial, fixed in Scop | `src/app.rs`, `src/vulkan/` |
| Math library | Scop | `src/utils/math.rs` |
| OBJ and PPM parsers | Scop. The OBJ structure still holds the cube; the PPM parser is no longer used | `src/parser/` |
| Cube mesh (`BoxMesh`) | Ours (tcros) | `src/model/box_mesh.rs` |
| Bones, skeleton, human | Ours (tcros) | `src/model/` |
| Matrix stack | Ours (nbacconn and tcros) | `src/matrix_stack.rs`, `src/model/skeleton.rs` |
| Animations (`.ron` files, animator, interpolation) | Ours (tcros) | `src/animation/`, `resources/animation/` |
| Camera | Ours (tcros) | `src/interactions/camera.rs` |
| Interface: Dear ImGui drawn with our own Vulkan pipeline, menu bar, windows, docking | Ours (nbacconn) | `src/ui/`, `shaders/imgui.*` |
| Podman container, Makefile | Ours (nbacconn, tcros for the first Makefile) | `podman/`, `Makefile` |

<!-- TODO(tcros) · 2 lines : qu'avez-vous retiré de Scop (textures, chargement de .obj, sélecteur de fichiers) et pourquoi ? -->
✍️

### How it works

The code explained step by step, from the bones to the pixels on the screen: [docs/how-it-works.md](docs/how-it-works.md).

### The math behind HumanGL

Every formula used in the code, from a bone's matrix to the camera: [docs/math.md](docs/math.md).

### Technical choices

The choices we made, the problem each one solves, and the alternatives we didn't keep: [docs/technical-choices.md](docs/technical-choices.md).

### Bugs & lessons learned

The bugs we met, how we fixed them, and what we learned: [docs/lessons.md](docs/lessons.md).

### Project structure

```text
.
├── Cargo.toml                     crates and their versions
├── Makefile                       build rules (see Instructions)
├── README.md                      this file
├── TODO.md                        our task list
├── docs/                          the in-depth part of this README
│   ├── diagrams/                  figures (SVG, light and dark themes) and make_diagrams.py
│   └── images/                    banner (make_banner.py), screenshots and animations (list in docs/images/README.md)
├── podman/
│   ├── Containerfile              image rust-vulkan-env: Rust, Vulkan, glslc, X11/Wayland libraries
│   └── run.sh                     runs a command in the container, with the GPU and the display
├── resources/
│   ├── animation/human/           the 8 animations (.ron)
│   ├── fonts/JetBrainsMono-Medium.ttf   font of the interface
│   ├── model/                     .obj files left from Scop
│   └── texture/                   .ppm file left from Scop
├── shaders/
│   ├── compile.sh                 compiles the 4 shaders with glslc (the .spv are not committed)
│   ├── shader.vert / shader.frag  the human: matrix and colour from the push constants
│   └── imgui.vert / imgui.frag    the interface
└── src/
    ├── main.rs                    window, event loop, mouse and keyboard
    ├── app.rs                     App: create, recreate_swapchain, destroy
    ├── app/
    │   ├── data.rs                AppData: every Vulkan handle
    │   ├── render.rs              one frame: animation, camera, command buffers, uniform buffer
    │   └── draw.rs                App::draw: draws one body part
    ├── matrix_stack.rs            MatrixStack: push, pop, top
    ├── model/
    │   ├── bone.rs                Bone, BoneBuilder, Bone::transform
    │   ├── skeleton.rs            Skeleton, world_matrices (the visit with the matrix stack)
    │   ├── human.rs               Human::woman: the 10 bones, their sizes and colours
    │   ├── box_mesh.rs            the 1×1×1 cube
    │   └── load_model.rs          cube → vertices and indices
    ├── animation/
    │   ├── keyframe.rs            KeyFrame: rotations, root, duration
    │   ├── animclip.rs            AnimationClip: sample, apply_pose (interpolation)
    │   ├── animator.rs            Animator: current clip, time, speed, loop
    │   ├── animate.rs             trait Animate
    │   └── load_clip.rs           reads the .ron files of a folder
    ├── interactions/
    │   ├── camera.rs              orbit camera: yaw, pitch, inertia
    │   └── key.rs                 keyboard: I and Escape
    ├── ui/
    │   ├── setup.rs               UiSystem: font, pipeline, buffers and style of the interface
    │   ├── menu_bar.rs            the menu bar and its popups
    │   ├── windows.rs             bone windows and bone search
    │   ├── animation_selector.rs  animation list
    │   ├── tiling.rs              window docking
    │   └── window_utils.rs        applies the actions of a frame
    ├── utils/
    │   ├── math.rs                vectors, Matrix4, Deg/Rad, perspective, look-at, lerp
    │   └── color.rs               Rgba
    ├── parser/                    OBJ and PPM parsers (from Scop)
    └── vulkan/                    the Vulkan objects (from the tutorial and Scop)
```

### Known limitations / future work

<!-- TODO(tcros) et TODO(nbacconn) : une puce par limite, le problème puis la piste. Chacun ses parties.
     Faits relevés dans le code, à garder, corriger ou retirer :
     - (tcros) Deux positions de repos différentes : au lancement (aucune animation), le Torso est à
       y = LEG_LENGTH = 84 (human.rs) et la tête sort de l'écran (la caméra vise (0, 0, 0)). Dès qu'une animation
       joue, `apply_pose` remplace l'anchor du Torso par `root` (≈ 0) : le corps descend de 84 et se recadre.
       Lancer `idle` au démarrage, ou ajouter LEG_LENGTH à `root` ?
     - (tcros) La caméra ne tourne qu'horizontalement : le pitch reste à −20° (le mouvement vertical de la souris
       est stocké dans angvel.y mais jamais utilisé). Pas de zoom à la molette.
     - (tcros) La vitesse d'animation existe (`Animator::change_speed`, de −5 à 5) mais rien ne l'appelle :
       elle n'est pas dans l'interface (le TODO.md la coche pourtant).
     - (tcros) Changer d'animation repart du temps 0 du nouveau clip, sans transition entre les deux clips.
     - (tcros) Le nom des os dans les .ron doit être exactement le label de l'os (« LeftForeArm ») : une faute de frappe
       ne donne pas d'erreur, l'os ne bouge simplement pas.
     - (tcros) Restes de Scop : parser PPM, resources/model, resources/texture, mip_levels.
     - (nbacconn) Les points du Makefile (voir Instructions).
     - (nbacconn) Pas de raccourci clavier pour ouvrir les fenêtres (Bones / Animations).
     - (les deux) Aucun test (`make test` ne lance rien). -->
✍️

## Why this README

<!-- TODO(nbacconn) · 3-4 lines (à écrire à deux si vous voulez)
     - À qui sert ce README (un dev qui découvre le projet, vous deux, quelqu'un qui découvre la 3D) ?
     - Qu'est-ce qu'il vous a appris en l'écrivant ? -->
✍️

---

## Resources

### References

**Project and base code**

- The HumanGL project subject, 42
- [Vulkan Tutorial (Rust), Kyle Mayes, with `vulkanalia`](https://kylemayes.github.io/vulkanalia/)
- [Scop](https://github.com/ficeloo/scop), by tcros: the starting point of this project

**Hierarchical models and matrix stacks**

<!-- TODO(tcros) et TODO(nbacconn) : ajoutez ce que vous avez vraiment lu (cours, vidéos, articles). -->

**Interface**

- [Dear ImGui](https://github.com/ocornut/imgui) and its Rust bindings [`imgui-rs` 0.12](https://docs.rs/imgui/0.12.0/imgui/)
- [`imgui-winit-support` 0.13](https://docs.rs/imgui-winit-support/0.13.0/imgui_winit_support/)

<!-- TODO(nbacconn) : ajoute ce qui t'a servi pour écrire le renderer ImGui sur Vulkan (exemples imgui_impl_vulkan, etc.). -->

**Animation files and tools**

- [RON (Rusty Object Notation)](https://github.com/ron-rs/ron) and [`serde`](https://serde.rs/)
- [`winit` 0.30](https://docs.rs/winit/0.30.0/winit/)
- [Podman documentation](https://docs.podman.io/)

### AI usage

AI was used very little for the technical part of this project. The list below is **to be checked and completed by tcros and nbacconn**.

- **This README:** structure, figures (`docs/diagrams/make_diagrams.py`), banner (`docs/images/make_banner.py`), screenshots and animations, tables, and the facts copied from the code (Claude, by Anthropic).

<!-- TODO(tcros) · 1-3 lines : pour quoi as-tu utilisé l'IA (explications, débogage, relecture) ? Rien d'autre ? -->
<!-- TODO(nbacconn) · 1-3 lines : pareil pour toi (interface, Podman, Makefile). -->
✍️
