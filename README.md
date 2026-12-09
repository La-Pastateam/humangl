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

HumanGL explores the basics of creating an animated model, moving from a matrix hierarchy to position calculations.  
We used Vulkan for the simple reason that we take pleasure in ~~suffering~~ understanding the inner workings of low-level 3D modelling, hence our choice of Rust as our primary language.  
Finally, much of this project stems directly from [Scop](https://github.com/ficeloo/scop), another 42 project.

### What you see

| Stay put (`idle`) | Walk | Jump |
| :---: | :---: | :---: |
| <img src="docs/images/idle.png" alt="The human standing still" width="260"> | <img src="docs/images/walk.webp" alt="The human walking" width="260"> | <img src="docs/images/jump.webp" alt="The human jumping: it crouches, leaves the ground with its arms up, then lands" width="260"> |

Every part of the body is the same cube, with its own size, colour and matrix. The interface is shown in [Instructions](#the-interface).

The same engine moves other bodies, with more bones, each read from a file:

| `man` (`walk_plus`) | `cat` (`lick`) | `tree` (`storm`) |
| :---: | :---: | :---: |
| <img src="docs/images/man.webp" alt="The man walking, with hands and feet" width="260"> | <img src="docs/images/cat.webp" alt="The cat sitting, licking its paw then washing its face" width="260"> | <img src="docs/images/tree.webp" alt="The apple tree in a storm: branches, leaves and apples swing" width="260"> |

### How it works, in 6 steps

<p align="center">
  <img src="docs/diagrams/six-steps.svg" alt="HumanGL in 6 steps: once at start, send one cube to the GPU, load the bodies, load the animations; then every frame: pose the bones, run the matrix stack, draw the cube once per bone and the interface on top" width="860">
</p>

The top row runs once, the bottom row many times per second. Each box is explained by one of the 4 parts below.

### The 4 key points

Four points sum up HumanGL. Each one has its own part below.

| Point | Where to see it | Where in the code |
| --- | --- | --- |
| [1. The movement patterns: walk, jump, stay put, and more](#1-the-movement-patterns) | **Animations → Load animation**, then click a name | `src/animation/`, `resources/bodies/human/animations/*.ron` |
| [2. Changing the size of a limb, in a file or at runtime](#2-changing-the-size-of-a-limb) | **Bones → Search bone**, click a bone, change **Dimension** | `src/ui/windows/bone.rs`, `resources/bodies/human/skeletons/*.ron` (field `dimension`) |
| [3. The drawing function: one call per body part](#3-the-drawing-function) | `App::draw`, called once per bone | `src/app/draw.rs`, `src/app/render.rs` |
| [4. The hierarchical model and the matrix stack](#4-the-hierarchical-model-and-the-matrix-stack) | the two figures of part 4 | `src/body/skeleton.rs`, `src/matrix_stack.rs`, `src/body/bone.rs` |

#### 1. The movement patterns

The subject asks for 3 moves: walk, jump and stay put. The human has 10, each in its own file in `resources/bodies/human/animations/`. Both humans, `woman` and `man`, can play them:

| Animation | Keyframes | Duration | Loops? |
| --- | ---: | ---: | :---: |
| `idle` (stay put) | 16 | 3.20 s | yes |
| `walk` | 16 | 1.00 s | yes |
| `jump` | 11 | 1.64 s | no |
| `t_pose` | 1 | | yes |
| `six_seven` | 16 | 0.90 s | yes |
| `orange_justice` | 160 | 4.00 s | yes |
| `default_dance` | 160 | 6.40 s | yes |
| `walk_plus` | 16 | 1.00 s | yes |
| `wave` | 10 | 2.27 s | no |
| `stretch` | 8 | 3.40 s | no |

> Note that every non-looping animation goes back to `idle` at the end

`walk_plus`, `wave`, `stretch` and `orange_justice` also move the hands and feet of `man`. `woman` has no hands or feet: for her, those bones are ignored. The cat and the tree have their own moves (see [More features](#more-features)).

To perform an animation, we need to determine the axis of rotation for each bone over time – a movement is, in fact, simply a succession of rotations around an axis, the pivot point !  

To do this, we use the `KeyFrame` structure, which records the position of all the bones in the skeleton at a given time, whilst also providing the duration of that position.  

To achieve a smooth movement, it is necessary to calculate the intermediate positions by interpolating between two `KeyFrames`  

<p align="center">
  <img src="docs/images/dance.webp" alt="The man dancing orange_justice: arms crossed in front, then a shrug, then a clap above the head" width="300"><br>
  <sub><code>orange_justice</code>, one of the 7 extra moves</sub>
</p>

#### 2. Changing the size of a limb

<u>At runtime</u>: **Bones → Search bone**, click a bone, then change **Dimension X / Y / Z**.  
**Reset** puts the size back, and **Bones → Reset bones** resets every bone (size and colour).  

Changing X, Y, or Z updates the bone's `dimension` field in memory right away. Because the UI and scene are drawn every frame in an immediate-mode loop, the next rendered frame immediately uses the new `dimension` in the bone's transform matrix—no restart or reload needed.

<u>In the files</u>: the field `dimension` of each bone, in `resources/bodies/human/skeletons/woman.ron` (or `man.ron`).


When the dimension of a member is modified, all child members are automatically repositioned – thanks to the matrix stack – whilst the `anchor` point is always calculated relative to the parent members, so they remain ‘glued’ together!  

| Before: `LeftUpperArm` is 28 long | After: 50 long, the forearm follows |
| :---: | :---: |
| <img src="docs/images/limb_before.png" alt="Bone window of LeftUpperArm, Y = 28" width="400"> | <img src="docs/images/limb_after.png" alt="Bone window of LeftUpperArm, Y = 50: the arm is longer and the forearm hangs lower" width="400"> |

#### 3. The drawing function

One rule shapes the drawing: *each body part is drawn by one and only one function call, which draws a 1×1×1 shape at the origin of the current matrix.* In HumanGL, this function is `App::draw` (`src/app/draw.rs`). It is called once per bone: 10 times per frame for `woman`, 312 times for the tree.

```rust
// src/app/render.rs, update_secondary_command_buffer(): once for each bone
let bone = &self.bodies.get_current_body().skeleton().bones()[model_index];
let transform = world[model_index]                 // the bone's matrix, from the matrix stack
    * Mat4::from_scale(bone.dimension())           // the 1×1×1 cube gets the bone's size
    * Mat4::from_translation(-bone.pivot);         // the joint goes to the origin
self.draw(command_buffer, &transform, &bone.color());
```

```rust
// src/app/draw.rs: send the matrix and the colour, then draw the cube (36 indices, 12 triangles)
self.device.cmd_push_constants(command_buffer, layout, vk::ShaderStageFlags::VERTEX, 0, transform_bytes);
self.device.cmd_push_constants(command_buffer, layout, vk::ShaderStageFlags::FRAGMENT, 64, color_bytes);
self.device.cmd_draw_indexed(command_buffer, self.data.indices.len() as u32, 1, 0, 0, 0);
```

Every body part has the same shape, so the GPU stores one 1×1×1 cube and each bone reuses it with its own matrix.  
This saves GPU memory, and resizing a limb only changes a matrix, so the vertices never have to be uploaded again.

#### 4. The hierarchical model and the matrix stack

**The hierarchy.** The human `woman` has 10 bones. Each bone except the Torso has a parent:

<p align="center">
  <img src="docs/diagrams/skeleton.svg" alt="The 10 bones: Torso is the root; Head, both upper arms and both thighs are its children; each forearm is the child of its upper arm, each lower leg the child of its thigh" width="860">
</p>

> The Torso is the root because every limb is attached to it, and it sits near the body's centre of mass, so moving it moves the whole body naturally.

**The matrix stack.** To compute where each bone is, we visit the tree from the Torso, and a stack of matrices remembers the parents:

<p align="center">
  <img src="docs/diagrams/matrix-stack.svg" alt="The matrix stack during the visit: push(Torso), push(LeftUpperArm), push(LeftForeArm), then two pops back to the Torso, then push(RightUpperArm)" width="860">
</p>

`push(M)` multiplies the current top matrix by `M` (`top * M`) and pushes the result onto the stack.  
`pop()` removes the top matrix to restore the parent's transform.  
Starting with the identity matrix at the base means root transforms apply in world space, and popping after visiting an arm's children prevents their transforms from leaking into the next sibling branch.

### Words to know

<!-- Une ligne par mot, en anglais, pour quelqu'un qui n'a jamais fait de 3D. -->

| Word | Meaning |
| --- | --- |
| **Bone** | One part of the body (head, forearm, thigh…), drawn as a box with its own size and colour. |
| **Skeleton** | All the bones linked as a tree: one root bone (the Torso), and every other bone has a parent and can have children that follow it. |
| **Anchor** | The point on the parent bone where the bone is attached, like the shoulder on the Torso. |
| **Pivot** | The point of the bone that it rotates around: its joint, like the elbow for the forearm. |
| **Matrix** | A 4×4 table of numbers used to move, rotate, or scale points and bones in 3D space. |
| **Matrix stack** | A push/pop stack of 4×4 matrices that keeps track of parent transforms while walking down the skeleton tree. |
| **Keyframe** | A snapshot of a pose (the rotation of each bone, plus any root movement) and the duration to reach the next pose. |
| **Interpolation** | Blending smoothly between two keyframes so the movement stays fluid instead of jumping from pose to pose. |

<!-- GPU, Vulkan, frame, shader: see the [Words to know of Scop](https://github.com/ficeloo/scop#words-to-know). -->

****

## Instructions

### Quick start

```sh
make          # build the image (first time only), the shaders and HumanGL in a Podman container, then run it
```

The first `make` builds the `rust-vulkan-env` image (a few minutes). HumanGL opens a 1024×768 window with the default body, the cat, in its rest pose. Choose a move in **Animations → Load animation**, and another body in **3D Model → Change model**. `I` lists the keyboard shortcuts, `Escape` quits.

The body shown at start is `DEFAULT_BODY` in `src/app.rs`.

Podman runs rootless containers with a consistent Rust, Vulkan, glslc, and display setup.

### Controls

| Input | Action |
| --- | --- |
| Right mouse button + drag | Turn the camera around the human. The camera keeps turning a little after you let go, then slows down. |
| `I` | Show / hide the list of shortcuts |
| `U` | Show / hide the whole interface |
| `M` | Open / close the body list (**3D Model → Change model**) |
| `B` | Open / close the bone list (**Bones → Search bone**) |
| `A` | Open / close the animation list (**Animations → Load animation**) |
| `R` | Reset the size and colour of every bone (**Bones → Reset bones**) |
| `Escape` | Quit (closing the window also quits) |

Keys are read by their **physical position**, named after a QWERTY layout. They are ignored while you type in a text field of the interface.

### The interface

| Menu | Entry | What it does |
| --- | --- | --- |
| **3D Model** | Change model | Opens the list of the bodies (`woman`, `man`, `cat`, `tree`), with a search field. Click a name to show that body. |
| **Bones** | Search bone | Opens the list of the bones of the current body, with a search field. Click a bone to open its window. |
| | Reset bones | Puts back the size and colour of every bone |
| **Animations** | Load animation | Opens the list of the animations of the current body, with a search field. Click a name to play it; **Stop animation** freezes the current pose. |

A **bone window** has 2 parts, each with its own **Reset** button:

- **Dimension:** X, Y and Z of the bone (the torso is 34 × 52 × 21).
- **Color:** R, G, B and A from 0 to 255, and a coloured button that opens a colour picker.

The **shortcut window** (`I`) lists every key, in the middle of the screen.

Drag a window against the left or right edge of the screen: it docks in a column (20 % of the width). Drag it away to undock it. The layout of the windows is saved in `imgui.ini`.

<p align="center">
  <img src="docs/images/interface.png" alt="The interface: the menu bar at the top, the body list and the animation list docked on the left, the window of LeftUpperArm docked on the right" width="720"><br>
  <sub>The menu bar, the body list and the animation list docked on the left, and the window of <code>LeftUpperArm</code> docked on the right</sub>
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
- **Limb sizes easy to change:** at runtime in the bone windows, or in the skeleton file with the field `dimension`. The other parts reposition themselves.
- **Home-made math:** vectors, 4×4 matrices, rotations, perspective and look-at in `src/utils/math.rs`, no math crate.

### More features

- **Other move patterns:** `six_seven`,  `orange_justice`, `default_dance`, `walk_plus`, `wave`, `stretch` and `t_pose`.
- **A graphical interface to change each body part:** size and colour of every bone, with a reset per field, per bone, or for all bones.
- **Change the body at runtime:** **3D Model → Change model** (or `M`) lists every body; click one to show it. Each body keeps its own animation and its own bone changes.
- **Skeletons from files, and several bodies:** every body is a `.ron` file. Bodies are grouped in families, and all the bodies of a family share its animations. <!-- TODO(tcros) · 1-2 lines : format du fichier (un os = label, parent_idx, color, dimension, anchor, pivot), ce que ça permet. -->

  | Family | Bodies (`skeletons/`) | Bones | Animations (`animations/`) |
  | --- | --- | ---: | --- |
  | `human` | `woman`, `man` (with hands and feet) | 10, 14 | the 11 moves of [part 1](#1-the-movement-patterns) |
  | `cat` | `cat` | 15 | `idle`, `walk`, `sit`, `pounce` (one-shot), `lick` (250 keyframes, 10 s) |
  | `tree` | `tree`: an apple tree with roots, branches, leaves and 26 apples, on a patch of grass | 312 | `idle`, `wind`, `storm`, `swirl` (the wind turns all around), `shake` (one-shot); 75 to 120 keyframes each |

### Extras

<details>
<summary><b>Smaller features that make HumanGL easier to use</b></summary>

- **Bodies and animations in files:** every `.ron` file of `resources/bodies/<family>/skeletons/` and `resources/bodies/<family>/animations/` is loaded at start. A new body or a new move needs no new code.
- **Checks at load:** a skeleton is refused if a bone's parent comes after it in the list, or if two bones share a label.
- **Bones missing from a keyframe go back to their rest rotation,** so a bone moved by one animation does not stay frozen in the next one.
- **Smooth moves:** the pose between two keyframes is interpolated, so the moves stay smooth at any frame rate.
- **The whole body moves:** a keyframe can move the torso (`root`), so the human really leaves the ground when it jumps.
- **Looping or one-shot animations:** a one-shot animation (`jump`) goes back to `idle` when it ends.
- **Search fields:** in the body list, the bone list and the animation list.
- **Window docking:** the interface windows dock to the left or right side of the screen.
- **Orbit camera with inertia:** right click and drag to turn around the human.
- **Keyboard shortcuts:** one key per window (`M`, `B`, `A`), and a window that lists them (`I`).
- **Hide the interface (`U`):** for a clean view of the human.
- **Window resize and minimisation:** the swapchain is recreated at each resize, and rendering pauses while the window is minimised.
- **Podman container:** the same build environment on every computer.

</details>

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
| OBJ parser | Scop. Its structure (`ObjModel`) still holds the cube; reading `.obj` files (`parse_obj`) is no longer used, and the PPM parser was removed | `src/parser/obj.rs` |
| Cube mesh (`BoxMesh`) | Ours (tcros) | `src/model/box_mesh.rs` |
| Bones, skeletons, bodies, loading of the skeleton files | Ours (tcros) | `src/body/` |
| Matrix stack | Ours (nbacconn and tcros) | `src/matrix_stack.rs`, `src/body/skeleton.rs` |
| Animations (`.ron` files, animator, interpolation) | Ours (tcros) | `src/animation/`, `resources/bodies/*/animations/` |
| Files of `man`, `cat` and `tree`, and some human moves | Generated with AI (see [AI usage](#ai-usage)) | `resources/bodies/` |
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
│   ├── diagrams/                  figures (SVG, light and dark themes)
│   └── images/                    banner, screenshots and animations
├── podman/
│   ├── Containerfile              image rust-vulkan-env: Rust, Vulkan, glslc, X11/Wayland libraries
│   └── run.sh                     runs a command in the container, with the GPU and the display
├── resources/
│   ├── bodies/                    one folder per family
│   │   ├── human/
│   │   │   ├── skeletons/         woman.ron (10 bones), man.ron (14 bones)
│   │   │   └── animations/        the 11 human moves (.ron)
│   │   ├── cat/                   skeletons/cat.ron (15 bones), animations/ (5 moves)
│   │   └── tree/                  skeletons/tree.ron (312 bones), animations/ (5 moves)
│   └── fonts/JetBrainsMono-Medium.ttf   font of the interface
├── shaders/
│   ├── compile.sh                 compiles the 4 shaders with glslc (the .spv are not committed)
│   ├── shader.vert / shader.frag  the human: matrix and colour from the push constants
│   └── imgui.vert / imgui.frag    the interface
└── src/
    ├── main.rs                    window, event loop, mouse and keyboard; an error stops the loop and is returned by main
    ├── app.rs                     App: create, recreate_swapchain, destroy
    ├── app/
    │   ├── data.rs                AppData: every Vulkan handle
    │   ├── render.rs              one frame: animation, camera, command buffers, uniform buffer
    │   └── draw.rs                App::draw: draws one body part
    ├── matrix_stack.rs            MatrixStack: push, pop, top
    ├── model/
    │   ├── box_mesh.rs            the 1×1×1 cube
    │   └── load_model.rs          cube → vertices and indices
    ├── body/
    │   ├── bone.rs                Bone, BoneBuilder, Bone::transform
    │   ├── skeleton.rs            Skeleton, validate, world_matrices (the visit with the matrix stack)
    │   ├── load_skeleton.rs       reads a skeleton file, or every skeleton file of a folder
    │   ├── body3d.rs              Body3D: a skeleton and its animator; load_bodies_repo reads every family
    │   └── bodies.rs              Bodies: every body by name, and the current one
    ├── animation/
    │   ├── keyframe.rs            KeyFrame: rotations, root, duration
    │   ├── animclip.rs            AnimationClip: sample, apply_pose (interpolation)
    │   ├── animator.rs            Animator: current clip, time, speed, loop
    │   ├── animate.rs             trait Animate
    │   └── load_clip.rs           reads the .ron files of a folder
    ├── interactions/
    │   ├── camera.rs              orbit camera: yaw, pitch, inertia
    │   └── key.rs                 keyboard shortcuts: Escape, I, U, M, B, A, R
    ├── ui/
    │   ├── setup.rs               UiSystem: font, pipeline, buffers and style of the interface
    │   ├── menu_bar/              the menu bar (3D Model, Bones, Animations), its buttons and popups
    │   ├── windows/
    │   │   ├── draw.rs            draw_ui: draws every window of the frame
    │   │   ├── search_model.rs    body list
    │   │   ├── search_bone.rs     bone list
    │   │   ├── bone.rs            bone window: dimension and colour
    │   │   ├── search_animation.rs  animation list
    │   │   ├── info.rs            shortcut window
    │   │   └── utils.rs           applies the actions of a frame
    │   └── tiling.rs              window docking
    ├── utils/
    │   ├── math.rs                vectors, Matrix4, Deg/Rad, perspective, look-at, lerp
    │   └── color.rs               Rgba
    ├── parser/obj.rs              OBJ parser (from Scop): its ObjModel holds the cube
    └── vulkan/                    the Vulkan objects (from the tutorial and Scop)
```

### Known limitations / future work

<!-- TODO(tcros) et TODO(nbacconn) : une puce par limite, le problème puis la piste. Chacun ses parties.
     Faits relevés dans le code, à garder, corriger ou retirer :
     - (tcros) Un squelette n'a pas de rotation de repos : sans animation, l'arbre est tout droit (branches,
       feuilles et pommes à la verticale) ; elles ne s'inclinent que dans les clips. Lancer `idle` au démarrage ?
     - (tcros) Les fichiers de l'arbre pèsent 7 Mo (312 os × 75 à 120 keyframes par clip).
     - (tcros) La caméra ne tourne qu'horizontalement : le pitch reste à −20° (le mouvement vertical de la souris
       est stocké dans angvel.y mais jamais utilisé). Pas de zoom à la molette.
     - (tcros) La vitesse d'animation existe (`Animator::change_speed`, de −5 à 5) mais rien ne l'appelle :
       elle n'est pas dans l'interface (le TODO.md la coche pourtant).
     - (tcros) Changer d'animation repart du temps 0 du nouveau clip, sans transition entre les deux clips.
     - (tcros) Le nom des os dans les .ron doit être exactement le label de l'os (« LeftForeArm ») : une faute de frappe
       ne donne pas d'erreur, l'os reste simplement dans sa rotation de repos.
     - (tcros) Restes de Scop : `parse_obj` (lecture des .obj) et le champ `mip_levels` d'AppData ne servent plus.
     - (tcros, si tu veux) Si `recreate_swapchain` échoue en plein milieu, `destroy` peut détruire une seconde fois
       des objets déjà détruits (leurs handles restent dans `data`) : rare, le programme se ferme de toute façon.
     - (nbacconn) Les points du Makefile (voir Instructions).
     - (nbacconn) En changeant de corps, une fenêtre d'os ouverte reste ouverte et montre l'os de même indice
       dans le nouveau corps (un autre os), ou se ferme s'il n'existe pas (`collect_windows`). À vérifier.
     - (les deux) Aucun test (`make test` ne lance rien). -->
✍️

## Why this README

This README is written for anyone discovering the project—whether a teammate, a fellow student with no 3D background, or a developer reading the code—as well as a reference for ourselves. Writing it helped clarify how our immediate-mode UI, matrix stack, and modular file layout fit together, and highlighted rough edges we still want to polish.

---

## Resources

### References

**Project and base code**

- The HumanGL project subject, 42
- [Vulkan Tutorial (Rust), Kyle Mayes, with `vulkanalia`](https://kylemayes.github.io/vulkanalia/)
- [Scop](https://github.com/ficeloo/scop), by tcros: the starting point of this project

**Hierarchical models and matrix stacks**

- [Processing Forum](https://forum.processing.org/two/discussion/5022/understanding-the-concept-of-a-matrix-stack.html)
- [Stack overflow](https://stackoverflow.com/questions/3755998/what-is-the-point-of-the-matrix-stack-in-opengl)
- [Webgpu tutorial](https://webgpufundamentals.org/webgpu/lessons/webgpu-matrix-stacks.html)

**Interface**

- [Dear ImGui](https://github.com/ocornut/imgui) and its Rust bindings [`imgui-rs` 0.12](https://docs.rs/imgui/0.12.0/imgui/)
- [`imgui-winit-support` 0.13](https://docs.rs/imgui-winit-support/0.13.0/imgui_winit_support/)

**Animation files and tools**

- [RON (Rusty Object Notation)](https://github.com/ron-rs/ron) and [`serde`](https://serde.rs/)
- [`winit` 0.30](https://docs.rs/winit/0.30.0/winit/)
- [Podman documentation](https://docs.podman.io/)

### AI usage

AI was used very little for the technical part of this project. The list below is **to be checked and completed by tcros and nbacconn**.

- **This README:** structure, figures, banner, screenshots and animations, tables, and the facts copied from the code (Claude, by Anthropic, and Gemini, by Google).
- **Body and animation files:** `woman.ron` (converted from the old `Human::woman` code), `man.ron`, the cat and the tree (skeletons and animations), and the human moves `walk_plus`, `wave`, `stretch` and `orange_justice` were generated by Claude. The loading code (`src/body/`) is ours.
- **UI**: AI was used to understand the various functionalities of the imgui crate and sometimes to give a `Rust` syntax of a `C++` imgui function
<!-- TODO(tcros) · 1-3 lines : pour quoi as-tu utilisé l'IA (explications, débogage, relecture) ? Rien d'autre ? -->
<!-- TODO(nbacconn) · 1-3 lines : pareil pour toi (interface, Podman, Makefile). -->
