# How it works

[← Back to the README](../README.md#how-it-works)

> [!NOTE]
> This page is part of the [Technical overview](../README.md#technical-overview) of HumanGL. It follows the code, file by file, and uses the words of [Words to know](../README.md#words-to-know) and the names from the code (`written like this`).

<!-- Partie approfondie (priorité 2). Un paragraphe par section, 3 à 4 lignes, écrit directement en anglais sous le TODO.
     Les faits (tableaux, extraits, valeurs) sont déjà là : il reste l'explication.
     Sous chaque schéma : une phrase qui dit quoi regarder (optionnel, Claude peut l'écrire à la relecture). -->

| # | Section | Who writes |
| --- | --- | --- |
| 1 | [One cube for the whole body](#1-one-cube-for-the-whole-body) | tcros |
| 2 | [Bones and the skeleton](#2-bones-and-the-skeleton) | tcros |
| 3 | [The matrix stack](#3-the-matrix-stack) | nbacconn |
| 4 | [Rendering one frame](#4-rendering-one-frame) | tcros |
| 5 | [Animations](#5-animations) | tcros |
| 6 | [The camera](#6-the-camera) | tcros |
| 7 | [The interface on Vulkan](#7-the-interface-on-vulkan) | nbacconn |
| 8 | [Menu bar, windows and docking](#8-menu-bar-windows-and-docking) | nbacconn |
| 9 | [The build environment: Podman](#9-the-build-environment-podman) | nbacconn |

## 1. One cube for the whole body

<p align="center">
  <img src="diagrams/cube.svg" alt="The 1×1×1 cube centred on the origin: 8 corners from −0.5 to 0.5, each face cut into 2 triangles" width="860">
</p>

- `BoxMesh::new` (`src/model/box_mesh.rs`) builds a cube from −0.5 to 0.5 on each axis: 8 positions, 6 normals, 6 square faces cut into 2 triangles each.
- `load_model` (`src/model/load_model.rs`) turns it into vertices and 36 indices, sent once to the GPU (vertex and index buffers).
- Every bone reuses this cube: only the matrix and the colour change between two draws.

<!-- TODO(tcros) · 3-5 lines
     - Pourquoi un cube centré sur l'origine (de −0.5 à 0.5) et pas de 0 à 1 ?
     - Pourquoi réutiliser le parser OBJ de Scop (`ObjModel`) pour un cube écrit à la main ?
     - Qu'est-ce qu'on économise en n'envoyant qu'un cube au GPU ? -->
✍️

## 2. Bones and the skeleton

<p align="center">
  <img src="diagrams/anchor-pivot.svg" alt="LeftUpperArm and LeftForeArm, before and after the upper arm grows from 28 to 50: the translation a′ goes from the pivot of the upper arm to the anchor of the forearm, and grows with it" width="860">
</p>

A `Bone` (`src/body/bone.rs`). The index of a bone is its position in the skeleton's list.

| Field | Type | Meaning |
| --- | --- | --- |
| `label` | `String` | name, unique in the skeleton, also used in the animation files (`"LeftForeArm"`) |
| `parent_idx` | `Option<usize>` | position of the parent in the list, always smaller than the bone's own; `None` for the root (Torso) |
| `dimension` / `dimension_override` | `Vector3` / `Option<Vector3>` | size read from the file / size changed in the interface (`None` after Reset) |
| `color` / `color_override` | `Rgba` / `Option<Rgba>` | colour read from the file / colour changed in the interface (`None` after Reset) |
| `anchor` | `Vector3` | where the bone hangs on its parent, as a fraction of the parent's size |
| `pivot` | `Vector3` | the joint of the bone, as a fraction of its own size |
| `rotation` | `Vector3` | rotation in degrees around X, Y, Z, set by the animations (not in the file) |

The human `woman` (`resources/bodies/human/skeletons/woman.ron`):

| Bone | Size (X × Y × Z) | Parent | Anchor | Pivot |
| --- | --- | --- | --- | --- |
| Torso | 34 × 52 × 21 | | (0, 0, 0), in world units | (0, −0.5, 0) |
| Head | 16 × 20 × 18.5 | Torso | (0, 0.5, 0) | (0, −0.5, 0) |
| Left / Right UpperArm | 9 × 28 × 9 | Torso | (∓0.5, 0.5, 0) | (±0.5, 0.5, 0) |
| Left / Right ForeArm | 7.5 × 25 × 7.5 | UpperArm | (0, −0.5, 0) | (0, 0.5, 0) |
| Left / Right Thigh | 14.5 × 42 × 15.5 | Torso | (∓0.25, −0.5, 0) | (0, 0.5, 0) |
| Left / Right LowerLeg | 10.5 × 42 × 11 | Thigh | (0, −0.5, 0) | (0, 0.5, 0) |

An extract of the file:

```ron
Skeleton(
    bones: [
        Bone( // position 0
            label: "Torso",
            parent_idx: None,
            color: (50, 250, 50, 255),      // r, g, b, a from 0 to 255
            dimension: (34.0, 52.0, 21.0),
            anchor: (0.0, 0.0, 0.0),
            pivot: (0.0, -0.5, 0.0),
        ),
        // …
    ],
)
```

The skeletons are loaded at start, by family (`resources/bodies/<family>/`):

| Function | File | Role |
| --- | --- | --- |
| `load_skeleton` | `load_skeleton.rs` | reads one file with `serde` and `ron`, then calls `Skeleton::validate` |
| `Skeleton::validate` | `skeleton.rs` | refuses a bone whose parent comes after it, and two bones with the same label |
| `load_skeleton_repo` | `load_skeleton.rs` | reads every `.ron` of a `skeletons/` folder; the name of a body is its file name (`woman`) |
| `Body3D::load_bodies_repo` | `body3d.rs` | for each family: its animations, then one `Body3D` per skeleton, each with a copy of the animations |
| `Bodies::new` | `bodies.rs` | keeps every body by name and the current one (`DEFAULT_BODY` in `src/app.rs` at start, then the one picked in **3D Model → Change model**); refuses an unknown name |

Errors carry the name of the file (`anyhow::Context`). Bones can still be created in the code with a builder: `Bone::builder("Head").parent(0).dimension(HEAD_DIM)…build()` (`Body3D::woman`, the former `Human::woman`, no longer called: `woman.ron` replaces it).

<!-- TODO(tcros) · 3-5 lines
     - Pourquoi l'anchor et le pivot sont-ils en fraction de la taille (−0.5 à 0.5) plutôt qu'en unités ?
     - Pourquoi le pivot de l'avant-bras est-il (0, 0.5, 0) : le haut de l'os ?
     - Pourquoi le parent est-il désigné par sa position, et pourquoi doit-il venir avant l'enfant ?
     - Pourquoi des overrides (`Option`) plutôt qu'un champ `base_*` pour le Reset ?
     - Pourquoi l'os ne stocke-t-il plus de Matrix4 (cf. TODO.md, partie II.C) ? -->
✍️

## 3. The matrix stack

```rust
// src/matrix_stack.rs
pub fn push(&mut self, matrix: Mat4) {
    let top = *self.top();
    self.stack.push(top * matrix);
}
```

```rust
// src/body/skeleton.rs: depth-first visit, from each root
fn visit(&self, idx: usize, bone: &Bone, parent: Option<&Bone>, stack: &mut MatrixStack, result: &mut [Matrix4]) {
    stack.push(bone.transform(parent));
    result[idx] = *stack.top();
    self.children(idx)
        .for_each(|(child_idx, child)| self.visit(child_idx, child, Some(bone), stack, result));
    stack.pop();
}
```

- The stack starts with the identity matrix, and `pop` never removes it.
- `children(idx)` returns the children of a bone with their index: `(usize, &Bone)`.
- `world_matrices` returns one matrix per bone, in the order of the list, computed again at every frame.

The `Matrix Stack` is a tool used to compute the world position of each bone
taking in account the position of their parent.  
Because a single bone can be the parent of multiple children,
we need a tool that allow us to compute positions for one child branch
(we use `push` to go forward in this branch),
then to come back at the parent matrix (we use `pop` to come back),
and then to compute the following branches with the same method
(and this is done recursively).

## 4. Rendering one frame

<p align="center">
  <img src="diagrams/frame.svg" alt="One frame: wait, acquire, build the interface, animate; record the primary command buffer with 10 bone secondaries and 1 interface secondary; update the uniform buffer, submit, present" width="860">
</p>

`App::render` (`src/app/render.rs`), in order:

1. Wait for the frame's fence, then acquire a swapchain image (`OUT_OF_DATE_KHR` → recreate the swapchain).
2. Build the interface of this frame (`UiSystem::draw_ui`).
3. Compute `dt` (capped at 0.1 s), turn the camera, then `bodies.get_current_body_mut().update(dt)`: the animation poses the bones of the current body.
4. Record the primary command buffer: begin the render pass, `world_matrices()`, one secondary command buffer per bone (`App::draw`), then one secondary command buffer for the interface.
5. Update the uniform buffer: view and projection matrices.
6. Submit, then present. `SUBOPTIMAL_KHR` or `OUT_OF_DATE_KHR` → recreate the swapchain.

Settings: `MAX_FRAMES_IN_FLIGHT = 2`, MSAA with the highest sample count of the GPU, depth test on, back faces culled.

<!-- TODO(tcros) · 3-5 lines
     - Pourquoi les os passent-ils par des secondary command buffers (un par os) ?
     - Pourquoi borner dt à 0.1 s ?
     - Pourquoi la matrice de l'os passe-t-elle en push constant, et la vue / projection en uniform buffer ? -->
✍️

## 5. Animations

<p align="center">
  <img src="diagrams/timeline.svg" alt="A looping clip of 4 keyframes of 0.25 s: at t = 0.35, segment 1, p = 0.4, the angle goes from 20° to −10° and is 8°" width="860">
</p>

An animation is a `.ron` file in `resources/bodies/<family>/animations/` (extract of `human/animations/jump.ron`):

```ron
AnimationClip(
    name: "jump",
    looping: false,
    keyframes: [
        KeyFrame(
            duration: 0.15000,              // time to go from this keyframe to the next one
            root: (0.0, -16.0, 0.0),        // position of the root bone (Torso)
            bones: {
                "Torso": (15.0, 0.0, 0.0),  // rotation in degrees around X, Y, Z
                "LeftThigh": (-55.0, 0.0, 0.0),
                // …
            },
        ),
        // …
    ],
)
```

| Type | File | Role |
| --- | --- | --- |
| `KeyFrame` | `keyframe.rs` | rotations of the bones, `root`, `duration` |
| `AnimationClip` | `animclip.rs` | the keyframes; `compute_ends` (end time of each segment), `sample(t)`, `apply_pose(t, skeleton)` |
| `Animator` | `animator.rs` | the clips by name, the current clip, the time, the speed (−5 to 5) |
| `Animate` | `animate.rs` | trait: `update(dt)` and `skeleton()`, implemented by `Body3D` |
| `load_clip_repo` | `load_clip.rs` | reads every `.ron` of a folder; two clips with the same name is an error |

- `Animator::advance`: `time += dt × speed`, then modulo the duration if the clip loops, otherwise clamped to [0, duration].
- When a one-shot clip ends, `Body3D::update` switches to `idle`.
- `apply_pose` interpolates the bones whose `label` is in the keyframe, puts the other bones back to their rest rotation (0, 0, 0), and moves the root bone to `root`. A label that is not in the skeleton is ignored: `woman` can play a clip written for `man`.

<!-- TODO(tcros) · 3-4 lines
     - Pourquoi RON plutôt que JSON ou du code Rust ?
     - Comment `sample` trouve-t-il les deux keyframes autour de t (`ends`, `partition_point`) ?
     - Pourquoi, dans un clip qui boucle, la `duration` de la dernière keyframe sert-elle au retour vers la première ?
     - Comment avez-vous créé les 8 animations (à la main, avec un outil, un script) ? -->
✍️

## 6. The camera

`Camera` (`src/interactions/camera.rs`) turns around a target point, at a fixed distance:

| Value | At start |
| --- | --- |
| target | (0, 0, 0) |
| radius | 250 |
| yaw / pitch | 130° / −20° |
| sensitivity | 1.5 |
| friction `k` | 1.5 per second |

While the right mouse button is held, each mouse move adds to the angular speed (`add_angvel`). At every frame, the yaw moves by this speed × `dt`, and the speed decreases (`decelerate_angvel`).

<!-- TODO(tcros) · 3-4 lines
     - Pourquoi une vitesse angulaire avec friction plutôt que tourner directement de la distance de la souris ?
     - Pourquoi lire `DeviceEvent::MouseMotion` plutôt que la position du curseur (`WindowEvent::CursorMoved`) ? -->
✍️

## 7. The interface on Vulkan

<p align="center">
  <img src="diagrams/ui-pipeline.svg" alt="The interface at every frame: ImGui builds the draw lists, they are copied to the buffers of the frame in flight, recorded in a secondary command buffer, executed after the bones" width="860">
</p>

`UiSystem` (`src/ui/setup.rs`) draws Dear ImGui with its own Vulkan pipeline:

- **Font:** `JetBrainsMono-Medium.ttf`, 20 px × the DPI factor of the window, turned into a texture (the font atlas) with its own sampler and descriptor set.
- **Pipeline:** `shaders/imgui.vert` and `imgui.frag`; a push constant (scale, translate) turns ImGui's pixels into Vulkan coordinates: `scale = 2 / display_size`, `translate = −1 − display_pos × scale`.
- **Buffers:** one vertex buffer and one index buffer per frame in flight (5 000 vertices and 10 000 indices at start). When a frame needs more, the buffer is recreated 1.5 × bigger.
- **Drawing:** one secondary command buffer, executed after those of the bones, in the same render pass.
- **Input:** `imgui-winit-support` passes the window events to ImGui; the keys are ignored by HumanGL while ImGui uses the keyboard.

We use one `Vertex` and `Index` buffer per `frame_in_flight`
so if a window is modified or moved, it won't modify a `Vertex` or `Index`
buffer in use. 

## 8. Menu bar, windows and docking

<p align="center">
  <img src="diagrams/tiling.svg" alt="Docking: two zones under the menu bar, 20 % of the width each; two windows share the left zone; a free window released less than 25 px from the right edge docks in the right zone" width="860">
</p>

| Part | File | What it does |
| --- | --- | --- |
| Menu bar | `menu_bar/` | buttons **3D Model**, **Bones** and **Animations**; each opens a popup with its entries |
| Body list | `windows/search_model.rs` | filter by name, click to make that body the current one |
| Bone search | `windows/search_bone.rs` | filter by name, click to open the bone window |
| Bone window | `windows/bone.rs` | Dimension X/Y/Z, Color R/G/B/A and colour picker, Reset per part |
| Animation list | `windows/search_animation.rs` | filter by name, click to play, **Stop animation** |
| Shortcut window | `windows/info.rs` | the list of keys (`I`), centred, cannot be moved |
| Shortcuts | `src/interactions/key.rs` | one key, one `Signal` (`ToggleUi`, `ToggleSearchModel`…), handled in `main.rs` |
| Docking | `tiling.rs` | 2 zones (left and right), 20 % of the width (at least 140 px), a window docks when it comes within 25 px of the edge |
| Actions | `windows/utils.rs` | applies the changes of the frame (body, colours, sizes, animations, docking) after the windows are drawn |


The code is made so it's easy to add a new `menu` field, `tiling zone` or `window type`.
## 9. The build environment: Podman

- `podman/Containerfile`: from `rust:latest`, installs `libvulkan-dev`, `vulkan-tools`, `vulkan-validationlayers`, `glslc`, the X11 libraries, `libxkbcommon` and `libwayland-dev`, and `clippy`.
- `podman/run.sh`: builds the image if it is missing, detects Wayland or X11, and runs the command with `--device /dev/dri`, the display socket, and the project mounted on `/app`.

Because a container has no screen or GPU by default, `podman/run.sh`
bridges only the resources HumanGL needs from the host:
the repository is bind-mounted at `/app` so shaders and Rust binaries are built directly
into the host's `target/` folder, `/dev/dri` exposes the host GPU to Vulkan,
and the active display socket
(Wayland's `$XDG_RUNTIME_DIR/` `$WAYLAND_DISPLAY` or X11's `/tmp/.X11-unix`)
is mounted into the container so `winit` opens its window directly on the host desktop.  
Each `make` rule runs inside a disposable container (`--rm`) on top of the
`rust-vulkan-env` image, keeping the toolchain identical across machines without
requiring root privileges on the host.
