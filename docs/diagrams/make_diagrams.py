#!/usr/bin/env python3
"""HumanGL README diagrams (same look as Scop's: light and dark themes)."""
import sys
from pathlib import Path

OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent
HEAD = Path(__file__).with_name("svg_head.txt").read_text()  # CSS shared with the Scop diagrams

EXTRA_LIGHT = """
.boxorange{fill:#fff1e5;stroke:#bc4c00;stroke-width:1.2}
.boxblue{fill:#ddf4ff;stroke:#0969da;stroke-width:1.2}
.t-orange{fill:#bc4c00}
"""
EXTRA_DARK = """
.boxorange{fill:#3d1d00;stroke:#f0883e;stroke-width:1.2}
.boxblue{fill:#0c2d6b;stroke:#4493f8;stroke-width:1.2}
.t-orange{fill:#f0883e}
"""


def head(w, h, title):
    css = HEAD.replace("@media (prefers-color-scheme: dark) {",
                       EXTRA_LIGHT + "@media (prefers-color-scheme: dark) {" + EXTRA_DARK, 1)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" '
            f'viewBox="0 0 {w} {h}" role="img" aria-labelledby="title">\n'
            f'<title id="title">{title}</title>\n{css}\n'
            f'<rect x="0.5" y="0.5" width="{w-1}" height="{h-1}" rx="12" class="card"/>\n')


def text(x, y, s, size=12, cls="t-text", anchor="middle", mono=False):
    c = cls + (" mono" if mono else "")
    return (f'<text x="{x}" y="{y}" font-size="{size}" text-anchor="{anchor}" '
            f'class="{c}" xml:space="preserve">{s}</text>\n')


def box(x, y, w, h, cls="box"):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="8" fill="none" class="{cls}"/>\n'


def arrow(x1, y1, x2, y2, cls="boxline"):
    return (f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" fill="none" class="s-{cls}" '
            f'stroke-width="1.4" marker-end="url(#ar-{cls})"/>\n')


def path(d, cls="boxline"):
    return (f'<path d="{d}" fill="none" class="s-{cls}" stroke-width="1.4" '
            f'stroke-linejoin="round" marker-end="url(#ar-{cls})"/>\n')


# ── 1. Skeleton hierarchy ────────────────────────────────────────────────────
def skeleton():
    w, h = 860, 380
    s = head(w, h, "HumanGL skeleton: 10 bones, Torso is the root")
    bw, bh = 140, 46
    cols = [100, 260, 430, 600, 760]
    y0, y1, y2 = 50, 160, 270

    def node(cx, y, name, idx, cls):
        return (box(cx - bw / 2, y, bw, bh, cls)
                + text(cx, y + 20, name, 13, "t-text b", mono=True)
                + text(cx, y + 37, f"id {idx}", 11, "t-muted"))

    s += node(cols[2], y0, "Torso", 0, "boxgreen")
    s += text(cols[2] + bw / 2 + 10, y0 + 28, "root: no parent", 11, "t-muted", "start")
    children = [
        (cols[0], "LeftUpperArm", 2, "boxblue", ("LeftForeArm", 3)),
        (cols[1], "RightUpperArm", 4, "boxblue", ("RightForeArm", 5)),
        (cols[2], "Head", 1, "boxgreen", None),
        (cols[3], "LeftThigh", 6, "boxorange", ("LeftLowerLeg", 7)),
        (cols[4], "RightThigh", 8, "boxorange", ("RightLowerLeg", 9)),
    ]
    for cx, name, idx, cls, child in children:
        s += path(f"M{cols[2]},{y0 + bh + 4} L{cols[2]},{y0 + bh + 30} L{cx},{y0 + bh + 30} L{cx},{y1 - 4}")
        s += node(cx, y1, name, idx, cls)
        if child:
            s += arrow(cx, y1 + bh + 4, cx, y2 - 4)
            s += node(cx, y2, child[0], child[1], cls)
    s += text(40, 352, "An arrow goes from a parent to its child. A child is placed relative to its parent:",
              12, "t-muted", "start")
    s += text(40, 368, "turn the Torso and the 9 other bones follow; turn LeftUpperArm and only LeftForeArm follows.",
              12, "t-muted", "start")
    return s + "</svg>\n"


# ── 2. Matrix stack while visiting the skeleton ──────────────────────────────
def matrix_stack():
    w, h = 860, 420
    s = head(w, h, "The matrix stack while the skeleton is visited")
    steps = [
        ("push(Torso)", ["I", "M0"], "world[Torso]"),
        ("push(LeftUpperArm)", ["I", "M0", "M0·M2"], "world[LeftUpperArm]"),
        ("push(LeftForeArm)", ["I", "M0", "M0·M2", "M0·M2·M3"], "world[LeftForeArm]"),
        ("pop() · pop()", ["I", "M0"], "back to the Torso"),
        ("push(RightUpperArm)", ["I", "M0", "M0·M4"], "world[RightUpperArm]"),
    ]
    colw = 160
    x0 = 30
    base = 300
    cellh, cellw = 36, 120
    s += text(40, 34, "DEPTH-FIRST VISIT, FROM THE ROOT (src/model/skeleton.rs, src/matrix_stack.rs)",
              11.5, "t-muted b", "start")
    for i, (title, stack, result) in enumerate(steps):
        cx = x0 + i * colw + colw / 2
        s += text(cx, 66, f"Step {i + 1}", 12.5, "t-text b")
        s += text(cx, 86, title, 11.5, "t-text", mono=True)
        for j, m in enumerate(stack):
            top = j == len(stack) - 1
            y = base - (j + 1) * cellh
            s += box(cx - cellw / 2, y, cellw, cellh - 4, "boxacc" if top else "box")
            s += text(cx, y + 22, m, 13, "t-text" if top else "t-muted", mono=True)
        s += f'<line x1="{cx - cellw / 2 - 6}" y1="{base + 2}" x2="{cx + cellw / 2 + 6}" y2="{base + 2}" class="s-muted" stroke-width="1.6"/>\n'
        s += text(cx, base + 24, "top of the stack", 11, "t-muted")
        s += text(cx, base + 42, result, 11.5, "t-acc b" if i != 3 else "t-muted", mono=i != 3)
        if i < len(steps) - 1:
            s += arrow(cx + 40, 62, cx + colw - 40, 62)
    s += text(40, 380, "Mi = transform of bone i, relative to its parent: translation to its anchor, then rotations X, Y, Z.",
              12, "t-muted", "start")
    s += text(40, 398, "push(M) puts top·M on the stack, pop() removes the top. The top is the bone's world matrix.",
              12, "t-muted", "start")
    return s + "</svg>\n"


# ── 3. HumanGL in 6 steps ────────────────────────────────────────────────────
def six_steps():
    w, h = 860, 340
    s = head(w, h, "HumanGL in 6 steps")
    bw, bh = 230, 86
    xs = [40, 315, 590]

    def card(x, y, title, l1, l2, cls):
        return (box(x, y, bw, bh, cls)
                + text(x + bw / 2, y + 31.7, title, 14, "t-text b")
                + text(x + bw / 2, y + 53.5, l1, 12, "t-muted")
                + text(x + bw / 2, y + 69.4, l2, 12, "t-muted"))

    s += text(40, 38, "ONCE, AT START", 11.5, "t-muted b", "start")
    top = [("1. Send one cube to the GPU", "a single 1×1×1 box,", "reused for every bone"),
           ("2. Build the human", "10 bones: size, colour,", "parent, anchor, pivot"),
           ("3. Load the animations", "every .ron file of", "resources/animation/human/")]
    for i, (t, a, b) in enumerate(top):
        s += card(xs[i], 52, t, a, b, "box")
        if i < 2:
            s += arrow(xs[i] + bw + 4, 95, xs[i + 1] - 4, 95)
    s += text(40, 198, "EVERY FRAME, MANY TIMES PER SECOND", 11.5, "t-muted b", "start")
    bottom = [("4. Pose the bones", "blend the two keyframes", "around the current time"),
              ("5. Run the matrix stack", "one world matrix", "per bone"),
              ("6. Draw", "the cube once per bone,", "then the interface on top")]
    for i, (t, a, b) in enumerate(bottom):
        s += card(xs[i], 212, t, a, b, "boxacc")
        if i < 2:
            s += arrow(xs[i] + bw + 4, 255, xs[i + 1] - 4, 255)
    s += path(f"M{xs[2] + bw / 2},142 L{xs[2] + bw / 2},162 L{xs[0] + bw / 2},162 L{xs[0] + bw / 2},208")
    s += path(f"M{xs[2] + bw + 4},255 L842,255 L842,320 L{xs[0] + bw / 2},320 L{xs[0] + bw / 2},302", "acc")
    return s + "</svg>\n"


# ── small helpers for the in-depth figures ───────────────────────────────────
def poly(pts, cls, extra=""):
    p = " ".join(f"{x:.1f},{y:.1f}" for x, y in pts)
    return f'<polygon points="{p}" class="{cls}" {extra}/>\n'


def seg(x1, y1, x2, y2, cls="s-muted", width=1.4, dash=False):
    d = ' stroke-dasharray="5 4"' if dash else ""
    return f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" class="{cls}" stroke-width="{width}"{d}/>\n'


def dot(x, y, cls, r=4.5):
    return f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r}" class="{cls}"/>\n'


# ── 4. The cube (how-it-works §1) ────────────────────────────────────────────
def cube():
    w, h = 860, 320
    s = head(w, h, "The 1×1×1 cube shared by every bone")
    S, cx, cy = 150, 200, 182

    def P(x, y, z):  # oblique view: the front face (z = 0.5) is a true square, depth goes up and right
        return (cx + x * S - z * 0.5 * S, cy - y * S + z * 0.38 * S)

    v = {(x, y, z): P(x, y, z) for x in (-.5, .5) for y in (-.5, .5) for z in (-.5, .5)}
    # hidden edges (the corner at the back: x=-0.5, y=-0.5, z=-0.5)
    back = (-.5, -.5, -.5)
    for a in v:
        for b in v:
            if a < b and sum(1 for i in range(3) if a[i] != b[i]) == 1 and back in (a, b):
                s += seg(*v[a], *v[b], "s-muted", 1.1, dash=True)
    # visible faces: top (y=+.5), right (x=+.5), front (z=+.5)
    top = [v[(-.5, .5, -.5)], v[(.5, .5, -.5)], v[(.5, .5, .5)], v[(-.5, .5, .5)]]
    right = [v[(.5, -.5, -.5)], v[(.5, .5, -.5)], v[(.5, .5, .5)], v[(.5, -.5, .5)]]
    front = [v[(-.5, -.5, .5)], v[(.5, -.5, .5)], v[(.5, .5, .5)], v[(-.5, .5, .5)]]
    s += poly(top, "faint", 'stroke="none" fill-opacity="0.9"')
    s += poly(right, "faint", 'stroke="none" fill-opacity="0.6"')
    s += poly([front[0], front[1], front[2]], "fillacc")
    s += poly([front[0], front[2], front[3]], "fillgreen")
    for face in (top, right, front):
        for i in range(4):
            s += seg(*face[i], *face[(i + 1) % 4], "s-text", 1.4)
    s += seg(*front[0], *front[2], "s-text", 1.2, dash=True)
    # origin and axes
    o = P(0, 0, 0)
    s += arrow(*o, *P(.32, 0, 0), "x") + arrow(*o, *P(0, .32, 0), "y") + arrow(*o, *P(0, 0, .32), "z")
    s += dot(*o, "m-text", 3.5)
    s += text(o[0] + 8, o[1] - 8, "(0, 0, 0)", 11, "t-text", "start", mono=True)
    for c, dx, dy, anchor in (((.5, .5, .5), 10, 14, "start"), ((-.5, -.5, .5), 0, 18, "middle"),
                              ((.5, -.5, -.5), 10, 4, "start"), ((-.5, .5, -.5), 0, -10, "middle")):
        x, y = v[c]
        lab = "(" + ", ".join(("0.5" if k > 0 else "−0.5") for k in c) + ")"
        s += dot(x, y, "m-text", 3) + text(x + dx, y + dy, lab, 10.5, "t-muted", anchor, mono=True)
    fx, fy = P(-.2, -.22, .5)
    s += text(fx, fy, "2 triangles", 11, "t-text b") + text(fx, fy + 14, "per face", 11, "t-muted")
    # facts
    x0 = 470
    s += text(x0, 52, "BoxMesh (src/model/box_mesh.rs)", 12, "t-muted b", "start")
    lines = [("8", "corners, from −0.5 to 0.5 on each axis"),
             ("6", "square faces, cut into 2 triangles each"),
             ("12", "triangles, 36 indices, sent once to the GPU"),
             ("10", "draws per frame: one per bone, each with its matrix")]
    for i, (n, t) in enumerate(lines):
        y = 96 + i * 46
        s += text(x0, y, n, 22, "t-acc b", "start")
        s += text(x0 + 44, y - 2, t, 13, "t-text", "start")
    s += text(x0, 290, "The centre is the origin: scaling the cube keeps it centred.", 12, "t-muted", "start")
    return s + "</svg>\n"


# ── 5. Anchor, pivot, and a bigger parent (how-it-works §2, math) ────────────
def anchor_pivot():
    w, h = 860, 500
    s = head(w, h, "Anchor and pivot: the forearm stays attached when the upper arm grows")
    k = 3.9
    top = 96

    def panel(cx, upper_len, title):
        out = text(cx, 40, title, 13.5, "t-text b")
        out += text(cx, 60, f"LeftUpperArm: 9 × {upper_len:g} × 9", 11.5, "t-muted", mono=True)
        uw, uh, fw, fh = 9 * k, upper_len * k, 7.5 * k, 25 * k
        ux = cx - uw / 2
        out += f'<rect x="{ux:.1f}" y="{top}" width="{uw:.1f}" height="{uh:.1f}" rx="3" class="boxblue"/>\n'
        out += f'<rect x="{cx - fw / 2:.1f}" y="{top + uh:.1f}" width="{fw:.1f}" height="{fh:.1f}" rx="3" class="boxblue" fill-opacity="0.6"/>\n'
        px, py = ux + uw, top          # pivot of the upper arm: (0.5, 0.5) = top right
        ax, ay = cx, top + uh          # anchor of the forearm: (0, -0.5) = bottom centre
        out += path(f"M{px:.1f},{py:.1f} L{ax + 3:.1f},{ay - 6:.1f}", "acc")
        out += dot(px, py, "m-red") + dot(ax, ay, "m-green")
        out += text(px + 10, py + 4, "pivot of UpperArm (0.5, 0.5)", 11, "t-red", "start", mono=True)
        out += text(px + 10, py + 19, "= origin of its matrix", 11, "t-muted", "start")
        out += text(ax + 12, ay - 4, "anchor of ForeArm (0, −0.5)", 11, "t-green", "start", mono=True)
        out += text(ax + 12, ay + 11, "= pivot of ForeArm (0, 0.5)", 11, "t-muted", "start", mono=True)
        mx, my = (px + ax) / 2, (py + ay) / 2
        out += text(mx - 14, my, "a′", 14, "t-acc b", "end", mono=True)
        out += text(cx, top + uh + fh + 26, "ForeArm", 11, "t-muted", mono=True)
        a2 = f"a′ = ((0,−0.5) − (0.5,0.5)) ⊙ (9, {upper_len:g}) = (−4.5, −{upper_len:g})"
        out += text(cx + 25, h - 62, a2, 11.5, "t-text", mono=True)
        return out

    s += panel(190, 28, "Before")
    s += panel(600, 50, "After: Y = 50")
    s += seg(420, 30, 420, h - 80, "s-muted", 1, dash=True)
    s += text(40, h - 26, "The anchor and the pivot are fractions of the size. a′ is computed again at every frame from the parent's size,",
              11.5, "t-muted", "start")
    s += text(40, h - 10, "so when the upper arm grows, the forearm moves down with its end.", 11.5, "t-muted", "start")
    return s + "</svg>\n"


# ── 6. One frame (how-it-works §4) ───────────────────────────────────────────
def frame():
    w, h = 860, 380
    s = head(w, h, "Rendering one frame")
    s += text(40, 36, "App::render (src/app/render.rs)", 11.5, "t-muted b", "start")
    bw, bh, gap = 180, 58, 20
    xs = [40 + i * (bw + gap) for i in range(4)]
    row1 = [("1. Wait", "the fence of this frame"), ("2. Acquire", "a swapchain image"),
            ("3. Build the interface", "UiSystem::draw_ui"), ("4. Animate", "camera, human.update(dt)")]
    for i, (t, sub) in enumerate(row1):
        s += box(xs[i], 52, bw, bh) + text(xs[i] + bw / 2, 76, t, 13, "t-text b") + text(xs[i] + bw / 2, 95, sub, 11, "t-muted", mono=i >= 2)
        if i < 3:
            s += arrow(xs[i] + bw + 3, 81, xs[i + 1] - 3, 81)
    # primary command buffer lane
    ly, lh = 150, 110
    s += path(f"M{xs[3] + bw / 2},{52 + bh + 4} L{xs[3] + bw / 2},{ly - 18} L{60},{ly - 18} L{60},{ly - 4}")
    s += f'<rect x="40" y="{ly}" width="780" height="{lh}" rx="10" class="lane"/>\n'
    s += text(56, ly + 22, "5. Record the primary command buffer: one render pass", 12.5, "t-text b", "start")
    cy = ly + 48
    s += box(56, cy, 92, 44) + text(102, cy + 27, "begin", 11.5, "t-text")
    for i in range(10):
        x = 166 + i * 42
        s += box(x, cy, 36, 44, "boxacc") + text(x + 18, cy + 27, f"{i}", 12, "t-text b", mono=True)
    s += text(166 + 10 * 42 / 2 - 3, cy + 62, "10 secondary command buffers: App::draw, one per bone", 11, "t-acc", mono=False)
    s += box(600, cy, 110, 44, "boxorange") + text(655, cy + 20, "interface", 11.5, "t-text b") + text(655, cy + 35, "1 secondary", 10.5, "t-muted")
    s += box(726, cy, 80, 44) + text(766, cy + 27, "end", 11.5, "t-text")
    # row 3
    y3 = 300
    row3 = [("6. Uniform buffer", "view and projection"), ("7. Submit", "to the graphics queue"), ("8. Present", "the image in the window")]
    xs3 = [40 + i * (bw + gap) for i in range(3)]
    s += path(f"M{766},{ly + lh + 4} L{766},{ly + lh + 16} L{xs3[0] + bw / 2},{ly + lh + 16} L{xs3[0] + bw / 2},{y3 - 4}")
    for i, (t, sub) in enumerate(row3):
        s += box(xs3[i], y3, bw, bh, "boxgreen" if i == 2 else "box") + text(xs3[i] + bw / 2, y3 + 24, t, 13, "t-text b") + text(xs3[i] + bw / 2, y3 + 43, sub, 11, "t-muted")
        if i < 2:
            s += arrow(xs3[i] + bw + 3, y3 + 29, xs3[i + 1] - 3, y3 + 29)
    s += text(640, y3 + 22, "The interface is recorded last,", 11.5, "t-muted", "start")
    s += text(640, y3 + 38, "so it is drawn on top of the bones.", 11.5, "t-muted", "start")
    return s + "</svg>\n"


# ── 7. The time line of a clip (how-it-works §5, math) ───────────────────────
def timeline():
    w, h = 860, 330
    s = head(w, h, "Finding the pose at time t")
    x0, x1, y = 90, 770, 120
    X = lambda t: x0 + (x1 - x0) * t
    s += text(40, 36, "A LOOPING CLIP OF 4 KEYFRAMES, 0.25 s EACH (like walk.ron, with 4 instead of 16)", 11.5, "t-muted b", "start")
    s += seg(x0, y, x1, y, "s-text", 1.6)
    for i in range(4):
        a, b = X(i * .25), X((i + 1) * .25)
        cls = "fillacc" if i == 1 else "faint"
        s += f'<rect x="{a + 2:.1f}" y="{y - 30}" width="{b - a - 4:.1f}" height="22" rx="5" class="{cls}"/>\n'
        s += text((a + b) / 2, y - 15, f"D{i} = 0.25" + ("  (K3 → K0)" if i == 3 else ""), 11, "t-text", mono=True)
    for i in range(5):
        x = X(i * .25)
        s += seg(x, y - 6, x, y + 6, "s-text", 1.6)
        s += text(x, y + 24, f"K{i % 4}", 12.5, "t-text b", mono=True)
        if i:
            s += text(x, y + 42, f"ends_{i - 1} = {i * .25:.2f}", 10.5, "t-muted", mono=True)
        else:
            s += text(x, y + 42, "0", 10.5, "t-muted", mono=True)
    t = .35
    s += seg(X(t), y - 40, X(t), y + 8, "s-red", 2)
    s += text(X(t), y - 47, "t = 0.35", 12, "t-red b", mono=True)
    # the computation
    s += text(40, 212, "i = first segment with ends_i > t = 1", 12.5, "t-text", "start", mono=True)
    s += text(40, 234, "p = (t − (ends_1 − D1)) / D1 = (0.35 − 0.25) / 0.25 = 0.4", 12.5, "t-text", "start", mono=True)
    # lerp bar
    bx0, bx1, by = 520, 800, 222
    s += seg(bx0, by, bx1, by, "s-muted", 3)
    s += dot(bx0, by, "m-acc", 5) + dot(bx1, by, "m-acc", 5)
    s += text(bx0, by + 22, "K1: 20°", 11.5, "t-text", mono=True) + text(bx1, by + 22, "K2: −10°", 11.5, "t-text", mono=True)
    bp = bx0 + (bx1 - bx0) * .4
    s += dot(bp, by, "m-red", 6) + text(bp, by - 12, "lerp = 8°", 12, "t-red b", mono=True)
    s += text(40, 290, "θ = θ1 + (θ2 − θ1) · p = 20 + (−10 − 20) · 0.4 = 8°, for every bone of the keyframe, and for root.", 12, "t-muted", "start")
    s += text(40, 310, "In a looping clip, the last segment goes from K3 back to K0: its duration closes the loop.", 12, "t-muted", "start")
    return s + "</svg>\n"


# ── 8. The interface on Vulkan (how-it-works §7) ─────────────────────────────
def ui_pipeline():
    w, h = 860, 300
    s = head(w, h, "Drawing the interface with Vulkan")
    bw, bh, gap = 182, 96, 18
    xs = [40 + i * (bw + gap) for i in range(4)]
    steps = [("1. ImGui builds the frame", ["windows, menus, fields", "→ draw lists in pixels", "(CPU only)"], "box"),
             ("2. Copy to the GPU", ["vertex + index buffers", "of this frame in flight", "×1.5 if too small"], "boxacc"),
             ("3. Record", ["UI pipeline, font texture,", "push constants", "scale and translate"], "boxacc"),
             ("4. Execute", ["after the 10 bones,", "in the same render pass:", "drawn on top"], "boxgreen")]
    s += text(40, 36, "UiSystem (src/ui/setup.rs), at every frame", 11.5, "t-muted b", "start")
    for i, (t, lines, cls) in enumerate(steps):
        s += box(xs[i], 52, bw, bh, cls) + text(xs[i] + bw / 2, 78, t, 13, "t-text b")
        for j, l in enumerate(lines):
            s += text(xs[i] + bw / 2, 99 + j * 16, l, 11.5, "t-muted")
        if i < 3:
            s += arrow(xs[i] + bw + 3, 100, xs[i + 1] - 3, 100)
    # buffers per frame in flight
    y = 190
    s += text(40, y, "MAX_FRAMES_IN_FLIGHT = 2: two sets of buffers", 12, "t-text b", "start")
    for i, (lab, state) in enumerate((("frame 0", "read by the GPU"), ("frame 1", "written by the CPU"))):
        x = 40 + i * 230
        s += box(x, y + 14, 210, 56, "boxacc" if i else "box")
        s += text(x + 105, y + 37, f"{lab}: vertices, indices", 11.5, "t-text", mono=True)
        s += text(x + 105, y + 56, state, 11.5, "t-muted")
    s += text(520, y + 30, "With a single set, the CPU could overwrite", 11.5, "t-muted", "start")
    s += text(520, y + 47, "the interface while the GPU still draws it:", 11.5, "t-muted", "start")
    s += text(520, y + 64, "that was the tearing bug (commit 492b0d9).", 11.5, "t-muted", "start")
    s += text(40, 286, "Push constants: scale = 2 / display_size, translate = −1 − display_pos · scale (pixels → −1..1).", 11.5, "t-muted", "start")
    return s + "</svg>\n"


OUT.mkdir(parents=True, exist_ok=True)
(OUT / "skeleton.svg").write_text(skeleton())
(OUT / "matrix-stack.svg").write_text(matrix_stack())
(OUT / "six-steps.svg").write_text(six_steps())
(OUT / "cube.svg").write_text(cube())
(OUT / "anchor-pivot.svg").write_text(anchor_pivot())
(OUT / "frame.svg").write_text(frame())
(OUT / "timeline.svg").write_text(timeline())
(OUT / "ui-pipeline.svg").write_text(ui_pipeline())
print("ok")
