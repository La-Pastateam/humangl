# The math behind HumanGL

[← Back to the README](../README.md#the-math-behind-humangl)

Every formula below is copied from the code. Matrices are written in rows, even though they are stored in columns.

| Group | Formula | Code | Who explains |
| --- | --- | --- | --- |
| [Placing a bone](#placing-a-bone) | matrix of a bone relative to its parent | `Bone::transform` | tcros |
| | world matrix (matrix stack) | `MatrixStack::push`, `Skeleton::visit` | nbacconn |
| | matrix of the cube that is drawn | `update_secondary_command_buffer` | tcros |
| [From the bone to the screen](#from-the-bone-to-the-screen) | vertex shader, perspective, Vulkan correction | `shader.vert`, `update_uniform_buffer` | tcros |
| | interface: pixels to Vulkan coordinates | `imgui.vert`, `update_ui_scnd_cmd_buffer` | nbacconn |
| [Animation](#animation) | time of the clip | `Animator::advance` | tcros |
| | pose between two keyframes | `AnimationClip::sample`, `apply_pose`, `lerp` | tcros |
| [Camera](#camera) | position of the eye, inertia | `Camera::eye`, `add_angvel`, `decelerate_angvel` | tcros |
| [Colour](#colour) | 4 bytes to a colour | `shader.frag`, `Rgba::rgba_from_f32` | nbacconn |

<!-- Sous chaque formule : 1 à 2 lignes, directement en anglais (ce qu'elle calcule, pourquoi elle marche,
     un petit exemple chiffré si possible). C'est votre meilleure révision. -->

## Placing a bone

<p align="center">
  <img src="diagrams/anchor-pivot.svg" alt="Anchor and pivot of LeftForeArm, before and after LeftUpperArm grows from 28 to 50" width="860">
</p>

Matrix of bone $i$ relative to its parent $p$ (`Bone::transform`), with $a$ its anchor, $\delta$ the parent's pivot, $d_p$ the parent's dimension, and $\theta$ its rotation:

```math
a' = (a - \delta) \odot d_p \quad (\text{root: } a' = a)
\qquad
M_i = T(a') \cdot R_x(\theta_x) \cdot R_y(\theta_y) \cdot R_z(\theta_z)
```

$\odot$ multiplies component by component.

<!-- TODO(tcros), 1 à 2 lignes : pourquoi soustraire le pivot du parent, puis multiplier par sa taille ?
     Exemple chiffré : l'avant-bras gauche, anchor (0, −0.5, 0), parent UpperArm de pivot (0.5, 0.5, 0) et de taille 9 × 28 × 9. -->
✍️

World matrix (the top of the matrix stack, see [the figure](../README.md#4-the-hierarchical-model-and-the-matrix-stack)):

```math
W_{\text{root}} = M_{\text{root}}
\qquad
W_i = W_{\text{parent}(i)} \cdot M_i
```

<!-- TODO(nbacconn), 1 à 2 lignes : pourquoi l'ordre W_parent · M_i, et pas M_i · W_parent ? Écris W pour LeftForeArm. -->
✍️

Matrix of the drawn cube, with $d$ the bone's dimension and $q$ its pivot:

```math
\text{Model}_i = W_i \cdot S(d) \cdot T(-q)
```

<!-- TODO(tcros), 1 à 2 lignes : pourquoi T(−q) en dernier (donc appliqué en premier au cube) ?
     Où se trouve le pivot du cube après T(−q) ? -->
✍️

Rotation of angle $\theta$ around a unit axis $(x, y, z)$ (`from_axis_angle`), with $c = \cos\theta$, $s = \sin\theta$:

```math
R = \begin{pmatrix}
(1-c)x^2 + c & (1-c)xy - sz & (1-c)xz + sy & 0 \\
(1-c)xy + sz & (1-c)y^2 + c & (1-c)yz - sx & 0 \\
(1-c)xz - sy & (1-c)yz + sx & (1-c)z^2 + c & 0 \\
0 & 0 & 0 & 1
\end{pmatrix}
```

<!-- TODO(tcros), 1 ligne : que devient cette matrice pour l'axe X (1, 0, 0) ? -->
✍️

## From the bone to the screen

Vertex shader (`shaders/shader.vert`): `model` comes from the push constants, `view` and `proj` from the uniform buffer.

```math
\text{gl\_Position} = P \cdot V \cdot \text{Model}_i \cdot \begin{pmatrix} x \\ y \\ z \\ 1 \end{pmatrix}
```

```math
V = \text{look\_at\_rh}(\text{eye}, \text{target}, (0, 1, 0))
\qquad
P = C \cdot \text{perspective}(45°, \tfrac{w}{h}, 5, 1000)
```

```math
\text{perspective} = \begin{pmatrix}
\frac{f}{\text{aspect}} & 0 & 0 & 0 \\
0 & f & 0 & 0 \\
0 & 0 & \frac{far + near}{near - far} & \frac{2 \cdot far \cdot near}{near - far} \\
0 & 0 & -1 & 0
\end{pmatrix}
\quad f = \cot\left(\frac{fovy}{2}\right)
\qquad
C = \begin{pmatrix}
1 & 0 & 0 & 0 \\
0 & -1 & 0 & 0 \\
0 & 0 & \frac{1}{2} & \frac{1}{2} \\
0 & 0 & 0 & 1
\end{pmatrix}
```

<!-- TODO(tcros), 1 à 2 lignes : à quoi sert C (l'axe Y de Vulkan, la profondeur de 0 à 1) ?
     Pourquoi near = 5 et far = 1000 avec une caméra à 250 du centre ? -->
✍️

Interface (`shaders/imgui.vert`): ImGui gives positions in pixels, Vulkan wants −1 to 1.

```math
\text{scale} = \frac{2}{\text{display\_size}}
\qquad
\text{translate} = -1 - \text{display\_pos} \cdot \text{scale}
\qquad
\text{gl\_Position} = (\text{pos} \cdot \text{scale} + \text{translate},\ 0,\ 1)
```

<!-- TODO(nbacconn), 1 à 2 lignes : exemple avec une fenêtre de 1024 px de large : où arrivent les pixels 0, 512 et 1024 ? -->
✍️

## Animation

<p align="center">
  <img src="diagrams/timeline.svg" alt="Finding segment i and p for t = 0.35 in a clip of 4 keyframes of 0.25 s" width="860">
</p>

Time of the clip (`Animator::advance`), with $dt$ capped at 0.1 s and $speed \in [-5, 5]$:

```math
t \leftarrow t + dt \cdot speed
\qquad
t \leftarrow \begin{cases}
t \bmod \text{duration} & \text{if the clip loops (rem\_euclid)} \\
\text{clamp}(t, 0, \text{duration}) & \text{otherwise}
\end{cases}
```

<!-- TODO(tcros), 1 à 2 lignes : pourquoi rem_euclid plutôt que % (temps négatif avec une vitesse négative) ? -->
✍️

Pose between two keyframes (`compute_ends`, `sample`, `apply_pose`), with $D_k$ the `duration` of keyframe $k$:

```math
\text{ends}_i = \sum_{k=0}^{i} D_k
\qquad
i = \text{first segment with } \text{ends}_i > t
\qquad
p = \frac{t - (\text{ends}_i - D_i)}{D_i}
```

```math
\theta = \text{lerp}(\theta_i, \theta_{i+1}, p) = \theta_i + (\theta_{i+1} - \theta_i) \cdot p
\qquad
\text{root} = \text{lerp}(\text{root}_i, \text{root}_{i+1}, p)
```

<!-- TODO(tcros), 1 à 2 lignes : exemple chiffré avec walk.ron (16 keyframes de 0.0625 s) : à t = 0.1 s, quel segment, quel p ? -->
✍️

## Camera

Position of the eye (`Camera::eye`), with $r$ = 250 and the target at (0, 0, 0):

```math
\text{eye} = \text{target} - r \cdot (\cos(pitch)\sin(yaw),\ \sin(pitch),\ \cos(pitch)\cos(yaw))
```

Inertia, with $\Delta$ the mouse move (`x` inverted), sensitivity 1.5 and $k$ = 1.5:

```math
\omega \leftarrow \omega + 1.5 \cdot \Delta
\qquad
yaw \leftarrow yaw + \omega_x \cdot dt
\qquad
\omega \leftarrow \omega \cdot e^{-k \cdot dt}
```

<!-- TODO(tcros), 1 à 2 lignes : pourquoi e^(−k·dt) plutôt que ω × 0.95 à chaque frame ? (indice : 30 FPS contre 144 FPS) -->
✍️

## Colour

The colour of a bone is 4 bytes (`Rgba`), sent as one `uint` in the push constants. The fragment shader unpacks it:

```math
\text{outColor} = \text{unpackUnorm4x8}(c) = \left(\frac{r}{255}, \frac{g}{255}, \frac{b}{255}, \frac{a}{255}\right)
```

The colour picker works with floats from 0 to 1: `rgba_from_f32` does the opposite, `round(clamp(x, 0, 1) × 255)`.

<!-- TODO(nbacconn), 1 à 2 lignes : pourquoi envoyer 4 octets plutôt que 4 floats (taille des push constants : 64 + 4 octets) ? -->
✍️
