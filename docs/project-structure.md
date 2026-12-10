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
