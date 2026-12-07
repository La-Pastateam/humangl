#!/usr/bin/env python3
"""HumanGL README banner: the word HUMANGL built from boxes, and four humans
posed with the real skeleton (src/model/human.rs) and real keyframes
(resources/animation/human/*.ron), on the low-poly background of Scop's banner.

Run from the repository root:  python3 docs/images/make_banner.py
"""
import math
import random
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(__file__).with_name("banner.svg")
W, H = 900, 200

# ── Skeleton, copied from src/model/human.rs ─────────────────────────────────
LEG_LENGTH = 42.0 + 42.0
# name: (parent, dimension, anchor, pivot, colour)
GREEN_HEAD, GREEN, BLUE, ORANGE = (50, 150, 50), (50, 250, 50), (100, 100, 255), (250, 150, 0)
BONES = {
    "Torso": (None, (34, 52, 21), (0, LEG_LENGTH, 0), (0, -0.5, 0), GREEN),
    "Head": ("Torso", (16, 20, 18.5), (0, 0.5, 0), (0, -0.5, 0), GREEN_HEAD),
}
for side, s in (("Left", -1), ("Right", 1)):
    BONES[f"{side}UpperArm"] = ("Torso", (9, 28, 9), (s * 0.5, 0.5, 0), (-s * 0.5, 0.5, 0), BLUE)
    BONES[f"{side}ForeArm"] = (f"{side}UpperArm", (7.5, 25, 7.5), (0, -0.5, 0), (0, 0.5, 0), BLUE)
    BONES[f"{side}Thigh"] = ("Torso", (14.5, 42, 15.5), (s * 0.25, -0.5, 0), (0, 0.5, 0), ORANGE)
    BONES[f"{side}LowerLeg"] = (f"{side}Thigh", (10.5, 42, 11), (0, -0.5, 0), (0, 0.5, 0), ORANGE)


# ── 4×4 matrices (row-major here; the maths are the same as src/utils/math.rs) ─
def mul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)] for i in range(4)]


def translation(v):
    return [[1, 0, 0, v[0]], [0, 1, 0, v[1]], [0, 0, 1, v[2]], [0, 0, 0, 1]]


def scale(v):
    return [[v[0], 0, 0, 0], [0, v[1], 0, 0], [0, 0, v[2], 0], [0, 0, 0, 1]]


def rot(axis, deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    if axis == 0:
        return [[1, 0, 0, 0], [0, c, -s, 0], [0, s, c, 0], [0, 0, 0, 1]]
    if axis == 1:
        return [[c, 0, s, 0], [0, 1, 0, 0], [-s, 0, c, 0], [0, 0, 0, 1]]
    return [[c, -s, 0, 0], [s, c, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]


def apply(m, p):
    return [sum(m[i][k] * (p[k] if k < 3 else 1) for k in range(4)) for i in range(3)]


def bone_transform(name, rotation, root):
    """Bone::transform, with the root anchor replaced by `root` like apply_pose."""
    parent, _, anchor, _, _ = BONES[name]
    if parent is None:
        a = root
    else:
        _, pd, _, pp, _ = BONES[parent]
        a = [(anchor[i] - pp[i]) * pd[i] for i in range(3)]
    r = rotation.get(name, (0, 0, 0))
    return mul(mul(mul(translation(a), rot(0, r[0])), rot(1, r[1])), rot(2, r[2]))


def world_matrices(rotation, root):
    """Skeleton::world_matrices: depth-first visit with a matrix stack."""
    result, stack = {}, [[[1 if i == j else 0 for j in range(4)] for i in range(4)]]

    def visit(name):
        stack.append(mul(stack[-1], bone_transform(name, rotation, root)))
        result[name] = stack[-1]
        for child, (p, *_rest) in BONES.items():
            if p == name:
                visit(child)
        stack.pop()

    visit("Torso")
    return result


def keyframe(clip, index):
    text = (ROOT / "resources/animation/human" / f"{clip}.ron").read_text()
    frames = text.split("KeyFrame(")[1:]
    f = frames[index]
    num = r"(-?[\d.]+)"
    m = re.search(rf"root:\s*\(\s*{num},\s*{num},\s*{num}\s*\)", f)
    root = [float(m.group(i)) for i in (1, 2, 3)] if m else [0.0, 0.0, 0.0]
    rotation = {n: (float(x), float(y), float(z))
                for n, x, y, z in re.findall(rf'"(\w+)":\s*\(\s*{num},\s*{num},\s*{num}\s*\)', f)}
    return rotation, root


# ── Drawing a posed human: every bone is the 1×1×1 cube ─────────────────────
CUBE = [(x, y, z) for x in (-0.5, 0.5) for y in (-0.5, 0.5) for z in (-0.5, 0.5)]
FACES = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
LIGHT = (-0.35, 0.75, 0.55)


def norm(v):
    n = math.sqrt(sum(c * c for c in v)) or 1
    return [c / n for c in v]


def view(p, yaw, pitch):
    cy, sy = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    x, z = p[0] * cy + p[2] * sy, -p[0] * sy + p[2] * cy
    cp, sp = math.cos(math.radians(pitch)), math.sin(math.radians(pitch))
    y, z = p[1] * cp - z * sp, p[1] * sp + z * cp
    return [x, y, z]


def human(clip, index, cx, ground, px, yaw, pitch=-12):
    rotation, root = keyframe(clip, index)
    root = [root[0], root[1] + LEG_LENGTH, root[2]]  # feet on the ground when root = 0
    world = world_matrices(rotation, root)
    polys = []
    for name, (_, dim, _, pivot, colour) in BONES.items():
        model = mul(mul(world[name], scale(dim)), translation([-c for c in pivot]))
        corners = [view(apply(model, c), yaw, pitch) for c in CUBE]
        centre = [sum(c[i] for c in corners) / 8 for i in range(3)]
        for face in FACES:
            pts = [corners[i] for i in face]
            fc = [sum(p[i] for p in pts) / 4 for i in range(3)]
            e1 = [pts[1][i] - pts[0][i] for i in range(3)]
            e2 = [pts[3][i] - pts[0][i] for i in range(3)]
            n = norm([e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]])
            if sum(n[i] * (fc[i] - centre[i]) for i in range(3)) < 0:
                n = [-c for c in n]
            if n[2] <= 0.02:
                continue
            light = 0.55 + 0.45 * max(0.0, sum(a * b for a, b in zip(n, norm(LIGHT))))
            col = "#%02x%02x%02x" % tuple(min(255, int(c * light)) for c in colour)
            pts2 = " ".join(f"{cx + px * p[0]:.1f},{ground - px * p[1]:.1f}" for p in pts)
            polys.append((fc[2], f'<polygon points="{pts2}" fill="{col}" stroke="{col}" stroke-width="0.6" stroke-linejoin="round"/>'))
    polys.sort(key=lambda t: t[0])
    lift = max(0.0, root[1] - LEG_LENGTH) * px
    shadow = (f'<ellipse cx="{cx:.1f}" cy="{ground + 2:.1f}" rx="{max(10, 22 - lift / 4):.1f}" '
              f'ry="4" class="shadow"/>')
    return shadow + "\n" + "\n".join(p for _, p in polys)


# ── The word HUMANGL, in boxes ──────────────────────────────────────────────
# each letter: rectangles (x, y, w, h) on a 5 × 7 grid
LETTERS = {
    "H": [(0, 0, 1, 7), (4, 0, 1, 7), (1, 3, 3, 1)],
    "U": [(0, 0, 1, 6), (4, 0, 1, 6), (0, 6, 5, 1)],
    "M": [(0, 0, 1, 7), (4, 0, 1, 7), (1, 1, 1, 1), (3, 1, 1, 1), (2, 2, 1, 1)],
    "A": [(0, 1, 1, 6), (4, 1, 1, 6), (0, 0, 5, 1), (1, 3, 3, 1)],
    "N": [(0, 0, 1, 7), (4, 0, 1, 7), (1, 1, 1, 2), (2, 3, 1, 1), (3, 4, 1, 2)],
    "G": [(0, 0, 5, 1), (0, 1, 1, 5), (0, 6, 5, 1), (4, 3, 1, 3), (2, 3, 2, 1)],
    "L": [(0, 0, 1, 7), (1, 6, 4, 1)],
}


def word(text, x0, y0, unit, depth, gap=1.6):
    out = []
    shade = 0
    x = x0
    for ch in text:
        for (gx, gy, gw, gh) in LETTERS[ch]:
            x1, y1 = x + gx * unit + gap, y0 + gy * unit + gap
            w, h = gw * unit - 2 * gap, gh * unit - 2 * gap
            d = depth
            top = f"{x1:.1f},{y1:.1f} {x1 + d:.1f},{y1 - d:.1f} {x1 + w + d:.1f},{y1 - d:.1f} {x1 + w:.1f},{y1:.1f}"
            side = f"{x1 + w:.1f},{y1:.1f} {x1 + w + d:.1f},{y1 - d:.1f} {x1 + w + d:.1f},{y1 + h - d:.1f} {x1 + w:.1f},{y1 + h:.1f}"
            out.append(f'<polygon points="{top}" class="ltop"/>')
            out.append(f'<polygon points="{side}" class="lside"/>')
            out.append(f'<rect x="{x1:.1f}" y="{y1:.1f}" width="{w:.1f}" height="{h:.1f}" class="s{shade % 4}"/>')
            shade += 1
        x += 6 * unit
    return "\n".join(out)


# ── Low-poly background, like Scop's banner ─────────────────────────────────
def background(seed=42):
    rnd = random.Random(seed)
    step = 46
    cols, rows = W // step + 3, H // step + 3
    pts = [[(i * step - step + rnd.uniform(-14, 14), j * step - step + rnd.uniform(-14, 14))
            for i in range(cols)] for j in range(rows)]
    out = []
    for j in range(rows - 1):
        for i in range(cols - 1):
            a, b, c, d = pts[j][i], pts[j][i + 1], pts[j + 1][i + 1], pts[j + 1][i]
            for tri in ((a, b, c), (a, c, d)):
                p = " ".join(f"{x:.1f},{y:.1f}" for x, y in tri)
                out.append(f'<polygon points="{p}" class="b{rnd.randrange(9)}"/>')
    return "\n".join(out)


STYLE = """<style>
.bg{fill:#f3f4f6}
.bgl{stroke:#f3f4f6}
.b0{fill:#e6e6e8} .b1{fill:#e7e7e9} .b2{fill:#e8e8ea} .b3{fill:#eaeaec} .b4{fill:#ebebed}
.b5{fill:#ececee} .b6{fill:#eeeef0} .b7{fill:#efeff1} .b8{fill:#f0f0f2}
.s0{fill:#313131} .s1{fill:#3c3c3c} .s2{fill:#363636} .s3{fill:#444444}
.ltop{fill:#6e6e6e} .lside{fill:#1e1e1e}
.shadow{fill:#000000;opacity:0.12}
@media (prefers-color-scheme: dark) {
.bg{fill:#0d0f14}
.bgl{stroke:#0d0f14}
.b0{fill:#101014} .b1{fill:#111115} .b2{fill:#121216} .b3{fill:#131317} .b4{fill:#141418}
.b5{fill:#151519} .b6{fill:#16161a} .b7{fill:#17171b} .b8{fill:#18181c}
.s0{fill:#cbcbcb} .s1{fill:#bdbdbd} .s2{fill:#c4c4c4} .s3{fill:#b5b5b5}
.ltop{fill:#eeeeee} .lside{fill:#7a7a7a}
.shadow{fill:#000000;opacity:0.45}
}
</style>"""


def banner():
    unit, depth = 13.0, 6.0
    text_w = 7 * 6 * unit - unit
    x0 = (W - text_w) / 2
    y0 = (H - 7 * unit) / 2 + 4
    ground = 184
    px = 0.74
    return "\n".join([
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-labelledby="title">',
        '<title id="title">HumanGL</title>',
        STYLE,
        f'<clipPath id="card"><rect width="{W}" height="{H}" rx="14"/></clipPath>',
        '<g clip-path="url(#card)">',
        f'<rect width="{W}" height="{H}" class="bg"/>',
        '<g class="bgl" stroke-width="1">',
        background(),
        '</g>',
        human("idle", 0, 50, ground, px, yaw=25),
        human("walk", 4, 118, ground, px, yaw=70),
        word("HUMANGL", x0, y0, unit, depth),
        human("jump", 4, 782, ground, px, yaw=-55),
        human("orange_justice", 8, 846, ground, px, yaw=-20),
        '</g>',
        '</svg>',
    ]) + "\n"


OUT.write_text(banner())
print(f"wrote {OUT}")
