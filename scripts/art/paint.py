"""Paint the original Pleatwake character cells on an integer pixel grid."""

import argparse
import json
from math import cos, hypot, radians, sin
from pathlib import Path

from PIL import Image, ImageDraw

SOURCE_DIR = Path(__file__).resolve().parent
INK = "#182e39"
EDGE = "#253e43"
DEEP = "#234b51"
TEAL = "#32746c"
JADE = "#55a18a"
MINT = "#a4c7a1"
SALT = "#f5eac9"
IVORY = "#ddd6ae"
SHADE = "#afa98b"
DUSK = "#7b8074"
GOLD = "#efb96b"
EMBER = "#df5947"
RED = "#aa3940"
WINE = "#71353d"
SKIN = "#d68a65"
WARM = "#edaa7e"
LIME = "#d8e66d"
ACTIONS = ("idle", "attack", "hit", "guard", "heal", "win", "lose")


def offset(point, dx, dy):
    """Translate a point in local pixel coordinates.

    Args:
        point: Input (x, y) in pixels.
        dx: Horizontal offset in pixels.
        dy: Vertical offset in pixels.

    Returns:
        The translated (x, y) point.
    """
    return (point[0] + dx, point[1] + dy)


def rotated(origin, point, angle):
    """Rotate a local patch around its pivot in screen space.

    Args:
        origin: Canvas position of the pivot.
        point: Offset from the pivot before rotation, in pixels.
        angle: Clockwise rotation in degrees.

    Returns:
        A canvas point; rounding happens at draw time.
    """
    x, y = point
    t = radians(angle)
    return (origin[0] + x * cos(t) - y * sin(t), origin[1] + x * sin(t) + y * cos(t))


class Paint:
    """An RGBA cel and its pixel-grid drawing operations.

    Attributes:
        image: The 128-pixel square cel with transparent background.
        draw: Pillow drawing context for this cel.
    """

    def __init__(self):
        """Create one transparent cel."""
        self.image = Image.new("RGBA", (128, 128))
        self.draw = ImageDraw.Draw(self.image)

    def points(self, pts):
        """Snap vertices to the integer pixel grid.

        Args:
            pts: Fractional canvas coordinates.

        Returns:
            Pixel positions suitable for Pillow.
        """
        return [(round(x), round(y)) for x, y in pts]

    def polygon(self, pts, fill, edge=INK):
        """Paint a flat fabric or body panel.

        Args:
            pts: Ordered outline vertices in canvas coordinates.
            fill: Fill color.
            edge: Outline color, or None for an unoutlined patch.
        """
        self.draw.polygon(self.points(pts), fill, outline=edge)

    def line(self, pts, color=INK, w=1):
        """Paint a seam, pleat, or other stroke.

        Args:
            pts: Canvas vertices in stroke order.
            color: Stroke color.
            w: Stroke width in pixels.
        """
        self.draw.line(self.points(pts), fill=color, width=w, joint="curve")

    def box(self, x, y, w, h, color):
        """Paint a pixel-aligned rectangular accent.

        Args:
            x: Left edge in pixels.
            y: Top edge in pixels.
            w: Width in pixels.
            h: Height in pixels.
            color: Fill color.
        """
        self.draw.rectangle((round(x), round(y), round(x + w - 1), round(y + h - 1)), fill=color)

    def oval(self, pt, rx, ry, fill, outline=None):
        """Paint a rounded joint or detail.

        Args:
            pt: Center of the oval.
            rx: Horizontal radius in pixels.
            ry: Vertical radius in pixels.
            fill: Fill color.
            outline: Optional outline color.
        """
        x, y = pt
        self.draw.ellipse((round(x - rx), round(y - ry), round(x + rx), round(y + ry)), fill=fill, outline=outline)

    def tapered(self, pts, widths, color, edge=INK):
        """Paint joined fabric strips of varying width.

        Args:
            pts: Canvas points along the centerline.
            widths: Half-width, in pixels, at each centerline point.
            color: Fill color.
            edge: Optional outline color.
        """
        left = []
        right = []
        for frame, (x, y) in enumerate(pts):
            x0, y0 = pts[max(0, frame - 1)]
            x1, y1 = pts[min(len(pts) - 1, frame + 1)]
            ux = x1 - x0
            uy = y1 - y0
            h = max(0.01, hypot(ux, uy))
            nx, ny = -uy / h * widths[frame], ux / h * widths[frame]
            left.append((x + nx, y + ny))
            right.append((x - nx, y - ny))
        self.polygon(left + right[::-1], color, edge)


def spark(cel, x, y, size, col):
    """Paint one four-point thread glint.

    Args:
        cel: Destination cel.
        x: Glint center x.
        y: Glint center y.
        size: Ray length in pixels.
        col: Glint color.
    """
    cel.polygon(
        [
            (x, y - size),
            (x + 1, y - 1),
            (x + size, y),
            (x + 1, y + 1),
            (x, y + size),
            (x - 1, y + 1),
            (x - size, y),
            (x - 1, y - 1),
        ],
        col,
        None,
    )


def limb(cel, start, bend, end, widths, main, light):
    """Draw a bent, shaded limb between body joints.

    Args:
        cel: Destination cel.
        start: Proximal joint.
        bend: Middle joint.
        end: Distal joint.
        widths: Half-widths in pixels at the joints.
        main: Base color.
        light: Highlight color.
    """
    cel.tapered([start, bend, end], widths, main)
    cel.tapered(
        [offset(start, -1, -1), offset(bend, -1, -1), offset(end, -1, -1)],
        [widths[0] * 0.45, widths[1] * 0.45, 1],
        light,
        None,
    )


def foot(cel, heel):
    """Draw the runner’s right-facing boot at its heel.

    Args:
        cel: Destination cel.
        heel: Heel position relative to the common ground anchor.
    """
    x, y = heel
    cel.polygon(
        [
            (x - 4, y - 6),
            (x + 4, y - 6),
            (x + 5, y - 3),
            (x + 11, y - 2),
            (x + 13, y + 1),
            (x + 12, y + 3),
            (x - 5, y + 3),
            (x - 6, y + 1),
        ],
        INK,
    )
    cel.line([(x - 3, y), (x + 4, y), (x + 8, y - 1)], DUSK)


def neri_frame(action, frame, keys):
    """Paint one Neri cel, from the back silhouette to the foreground.

    Args:
        action: Named action row, such as idle or attack.
        frame: Zero-based keyframe inside the action.
        keys: Named rig positions and angles for this exact pose.

    Returns:
        A transparent 128 × 128 RGBA cel.
    """
    cel = Paint()
    # pelvis and shoulder axes are independently keyed so anticipation, brace and recoil bend the torso.
    hips = keys["hips"]
    shoulder = keys["shoulder"]
    tilt = keys["tilt"]
    hand = keys["front_hand"]
    backhand = keys["back_hand"]
    # wind-pulled split sash trails from the collar, independent of arm and body motion.
    wind = keys["sash_lift"]
    tail = [
        offset(shoulder, -8, 7),
        offset(shoulder, -20, 13),
        offset(shoulder, -33, 8 + wind),
        offset(shoulder, -43, 7 + wind),
        offset(shoulder, -53, 10 + wind),
    ]
    tail = [(max(x, 3), y) for x, y in tail]
    cel.tapered(tail, [5, 6, 4, 3, 0], EMBER)
    cel.tapered(
        [
            (max(4, x), min(112, y))
            for x, y in [
                offset(shoulder, -15, 11),
                offset(shoulder, -29, 17 + wind),
                offset(shoulder, -43, 17 + wind),
                offset(shoulder, -51, 23 + wind),
            ]
        ],
        [4, 4, 2, 0],
        RED,
    )
    cel.line(tail[1:-1], GOLD)
    # Back leg strides against the lead leg. Knees and heels shift independently.
    rear = (40, 112)
    lead = (77, 112)
    if action == "attack":
        rear = [(39, 112), (36, 112), (38, 112), (40, 112)][frame]
        lead = [(74, 112), (82, 112), (86, 112), (78, 112)][frame]
    if action == "hit":
        rear = [(40, 112), (34, 112), (32, 112), (38, 112)][frame]
        lead = [(77, 112), (75, 104), (71, 105), (73, 112)][frame]
    if action == "win":
        rear = (42, 112)
        lead = [(75, 112), (77, 105), (77, 98), (76, 110)][frame]
    if action == "lose":
        rear = [(39, 112), (38, 112), (35, 112), (33, 112)][frame]
        lead = [(75, 112), (73, 112), (75, 112), (77, 112)][frame]
    rear_knee = offset(hips, -12, 13) if action != "lose" else offset(hips, -14, 9)
    front_knee = offset(hips, 13, 14) if action != "lose" else offset(hips, 16, 8)
    limb(cel, offset(hips, -5, 0), rear_knee, offset(rear, 0, -4), [8, 6, 3], DEEP, TEAL)
    foot(cel, rear)
    limb(cel, offset(hips, 3, -1), front_knee, offset(lead, 0, -5), [9, 8, 4], IVORY, SALT)
    cel.line([offset(hips, 4, 5), offset(front_knee, -4, 1), offset(lead, -2, -8)], DUSK, 2)
    cel.tapered([offset(lead, 0, -9), offset(lead, 0, -1)], [5, 5], WINE)
    foot(cel, lead)
    # Broken-in cropped work jacket: dark side plane, bright taped pleat, copper fastening.
    arm_back_bend = (shoulder[0] - 16, (shoulder[1] + backhand[1]) / 2 + 3)
    limb(cel, offset(shoulder, -6, 3), arm_back_bend, backhand, [5, 5, 2], DEEP, TEAL)
    cel.oval(backhand, 3, 3, WARM, INK)
    cel.polygon(
        [
            offset(shoulder, -8, -2),
            offset(shoulder, 4, -3),
            offset(shoulder, 12, 2),
            offset(hips, 8, -7),
            offset(hips, 5, 0),
            offset(hips, -11, -2),
            offset(shoulder, -10, 8),
        ],
        JADE,
    )
    cel.polygon(
        [offset(shoulder, -8, 3), offset(shoulder, -2, 7), offset(hips, -3, -6), offset(hips, -9, -4)], TEAL, None
    )
    cel.polygon(
        [
            offset(shoulder, 6, -1),
            offset(shoulder, 9, 1),
            offset(hips, 1, -7),
            offset(hips, -4, -6),
            offset(shoulder, 2, 6),
        ],
        SALT,
        EDGE,
    )
    cel.line([offset(shoulder, -5, 9), offset(hips, -5, -8)], MINT)
    # Lapel pins and a row of bright selvedge stitches identify the runner at idle.
    cel.box(shoulder[0] - 5, shoulder[1] + 3, 2, 2, GOLD)
    for j in range(3):
        cel.box(hips[0] - 7 + j * 3, hips[1] - 4 - j // 2, 1, 1, GOLD)
    cel.polygon([offset(hips, -10, -5), offset(hips, 8, -8), offset(hips, 9, -2), offset(hips, -9, 1)], RED)
    cel.box(hips[0] - 1, hips[1] - 6, 4, 4, GOLD)
    cel.polygon(
        [
            offset(hips, -8, -1),
            offset(hips, -2, 0),
            offset(hips, -9, 12),
            offset(hips, -13, 15),
            offset(hips, -12, 7),
        ],
        EMBER,
    )
    # Short dark hair in a distinctive knotted crescent; angled profile, one large readable eye.
    head = offset(shoulder, 2, -15)

    def head_points(*pts):
        """Rotate local facial landmarks into this pose.

        Args:
            pts: Local vertices in pixels.

        Returns:
            Canvas coordinates of the landmarks.
        """
        return [rotated(head, p, tilt) for p in pts]

    def shape(pts, c, e=INK):
        """Paint a patch in head-local coordinates.

        Args:
            pts: Local vertices in pixels.
            c: Fill color.
            e: Optional outline color.
        """
        cel.polygon(head_points(*pts), c, e)

    shape(
        [
            (-13, -7),
            (-13, -14),
            (-17, -18),
            (-10, -17),
            (-7, -22),
            (-2, -17),
            (4, -16),
            (10, -11),
            (10, 0),
            (-4, 7),
            (-10, 5),
            (-13, 9),
            (-14, 1),
            (-19, 3),
        ],
        INK,
    )
    shape([(-15, -16), (-11, -14), (-10, -19), (-8, -16), (-7, -14), (-11, -11)], TEAL, None)
    shape(
        [
            (-9, -5),
            (-6, -11),
            (4, -12),
            (11, -8),
            (11, -3),
            (15, 1),
            (12, 3),
            (11, 9),
            (5, 11),
            (0, 10),
            (1, 15),
            (-6, 16),
            (-5, 8),
            (-10, 5),
        ],
        SKIN,
    )
    shape([(-1, -8), (5, -10), (10, -7), (9, -3), (13, 1), (11, 3), (10, 7), (5, 9), (1, 7), (-2, 2)], WARM, None)
    shape(
        [
            (-12, -9),
            (-7, -14),
            (4, -15),
            (11, -12),
            (12, -9),
            (7, -10),
            (4, -8),
            (2, -4),
            (-2, -5),
            (-5, 1),
            (-8, 0),
            (-9, 4),
            (-12, -2),
        ],
        INK,
    )
    shape([(-13, -8), (-8, -11), (-2, -12), (5, -12), (7, -10), (0, -10), (-6, -8), (-11, -5)], EMBER, None)
    cel.line(head_points((-12, -8), (-8, -10), (-5, -10)), GOLD)
    cel.oval(head_points((-8, 2))[0], 3, 3, SKIN, INK)
    cel.box(*head_points((-9, 4))[0], 2, 3, LIME)
    if action in ("lose", "heal") or action == "hit" and frame in (1, 2):
        cel.line(head_points((4, 0), (7, 1), (10, -1)), INK, 2)
    else:
        shape([(3, -2), (7, -4), (11, -3), (10, 0), (7, 1), (4, 0)], SALT)
        cel.box(*head_points((8, -3))[0], 2, 4, INK)
    cel.line(head_points((3, -5), (8, -6), (10, -5)), INK)
    cel.line(head_points((8, 6), (11, 5)), RED)
    cel.box(*head_points((3, 3))[0], 1, 1, WINE)
    shape([(-10, 9), (-4, 11), (3, 11), (7, 9), (5, 15), (-3, 18), (-10, 14)], RED)
    cel.line(head_points((-8, 10), (-3, 13), (2, 12)), GOLD)
    # Forearm and palm show explicit contact points. A shearing awl flashes during the strike.
    elbow = ((shoulder[0] + hand[0]) / 2, max(shoulder[1] + 9, hand[1] + (5 if action != "win" else 0)))
    if action == "attack" and frame in (1, 2):
        elbow = (shoulder[0] + 12, shoulder[1] + 4)
    if action == "win":
        elbow = offset(hand, -12, 12)
    if action == "guard":
        elbow = offset(hand, -3, 16)
    limb(cel, offset(shoulder, 5, 2), elbow, hand, [7, 5, 3], WARM, SKIN)
    cel.tapered(
        [offset(shoulder, 5, 2), ((shoulder[0] + 5 + elbow[0]) / 2, (shoulder[1] + 2 + elbow[1]) / 2), elbow],
        [7, 6, 5],
        TEAL,
    )
    cel.line([offset(shoulder, 3, 0), offset(shoulder, 8, 2), offset(elbow, -1, -3)], MINT, 2)
    cel.oval(hand, 3, 3, WARM, INK)
    if action not in ("guard", "heal", "lose"):
        angle = keys["awl_angle"]

        def blade(*pts):
            """Rotate awl vertices around the active wrist.

            Args:
                pts: Local vertices in pixels.

            Returns:
                Canvas coordinates of the blade.
            """
            return [rotated(hand, p, angle) for p in pts]

        cel.polygon(blade((0, -2), (5, -2), (18, -1), (22, -2), (16, 2), (4, 2)), SALT, INK)
        cel.line(blade((5, 1), (17, 0)), MINT)
        cel.line(blade((-4, -1), (3, -1)), GOLD, 2)
    elif action == "guard":
        # Braced diagonal cuff unfolds across the face.
        p = offset(hand, 5, -1)
        cel.polygon(
            [
                offset(p, -4, 0),
                offset(p, 1, -6),
                offset(p, 6, -3),
                offset(p, 8, 16),
                offset(p, 1, 24),
                offset(p, -2, 12),
            ],
            DEEP,
        )
        cel.line([offset(p, 1, -4), offset(p, 4, -2), offset(p, 6, 15), offset(p, 2, 19)], LIME, 2)
    elif action == "heal":
        bloom = offset(hand, 2, -7)
        r = [3, 5, 7, 4][frame]
        for ang, col in [(-150, JADE), (-110, LIME), (-66, SALT), (-20, MINT)]:
            cel.polygon(
                [
                    bloom,
                    rotated(bloom, (r, -2), ang),
                    rotated(bloom, (r + 2, 0), ang),
                    rotated(bloom, (r, 2), ang),
                ],
                col,
                None,
            )
        cel.box(*bloom, 2, 2, GOLD)
    return cel.image


# Each enemy has its own construction, posture keys, plumage/panels and facial language.


def kite_mite_frame(action, frame, keys):
    """Paint one Kite Mite cel, from the back silhouette to the foreground.

    Args:
        action: Named action row, such as idle or attack.
        frame: Zero-based keyframe inside the action.
        keys: Named rig positions and angles for this exact pose.

    Returns:
        A transparent 128 × 128 RGBA cel.
    """
    cel = Paint()
    x = keys["body_x"]
    y = keys["body_y"]
    blade = keys["wing_angle"]
    body = (x, y)
    # Tensioned tail with three clipped pennants; a segmented line conveys mass without a sprite shift.
    tip = (min(124, x + 47), max(9, y - 15 + blade // 2))
    tail = [offset(body, 13, 0), offset(body, 23, -9), offset(body, 34, -6 + blade // 5), tip]
    cel.line(tail, INK, 3)
    cel.line(tail, MINT)
    for j, p in enumerate(tail[1:3]):
        cel.polygon([offset(p, -1, -1), offset(p, 1, -9 + j), offset(p, 6, -11 + j), offset(p, 5, -4)], EMBER)
        cel.polygon([offset(p, 0, 1), offset(p, 8, 7), offset(p, 4, 8)], GOLD)
    for j in [2, 1, 0]:
        leg_x = x - 14 + j * 13
        heel = (leg_x - 16 + j * 7 + (5 if action == "attack" else 0), 112 - (3 if j == 1 else 0))
        if action == "win" and frame in (1, 2) or action == "hit" and frame == 1:
            heel = offset(heel, 4, -6 - j * 2)
        knee = (leg_x - 13 + j * 9, y + 9 + j * 2)
        cel.tapered(
            [(leg_x + 1, y + 4), knee, (heel[0] + 3, heel[1] - 8), heel, offset(heel, -5, 1)],
            [3, 3, 2, 1, 0],
            TEAL if j == 1 else DEEP,
        )
        cel.box(knee[0] - 2, knee[1] - 1, 3, 2, GOLD)
    # A folded rear sail and nearer split-panel kite wing, pivoting in opposite planes.
    anchor = offset(body, 5, -2)

    def wing(origin, angle, shape, fill, outline=INK):
        """Paint a kite wing panel at its hinge.

        Args:
            origin: Wing hinge on the canvas.
            angle: Clockwise angle in degrees.
            shape: Wing outline in local pixel coordinates.
            fill: Panel color.
            outline: Optional outline color.
        """
        cel.polygon([rotated(origin, p, angle) for p in shape], fill, outline)

    wing(anchor, -blade * 0.55, [(-9, 3), (-19, -8), (-30, -25), (-31, -34), (-10, -31), (6, -14), (11, 2)], TEAL)
    wing(anchor, -blade * 0.55, [(-26, -30), (-14, -23), (0, -7), (-17, -19)], MINT, None)
    sail_outline = [(-13, 0), (-8, -18), (6, -35), (17, -40), (31, -32), (39, -21), (30, -7), (11, 6)]
    wing(anchor, blade, sail_outline, IVORY)
    wing(anchor, blade, [(-12, 0), (7, -33), (17, -39), (12, -18), (7, -1)], SALT, EDGE)
    wing(anchor, blade, [(17, -39), (31, -31), (38, -21), (19, -17), (12, -18)], MINT)
    wing(anchor, blade, [(12, -18), (19, -17), (38, -21), (29, -7), (10, 4), (7, -1)], JADE)
    wing(anchor, blade, [(28, -31), (32, -29), (10, 2), (6, 3)], EMBER, None)
    cel.line([rotated(anchor, k, blade) for k in [(15, -32), (14, -28), (13, -24)]], GOLD)
    # Larval head in a triangular pilot hood: asymmetric horn, huge jewel eye, neck clasps.
    head = offset(body, -14, 0)
    tilt = blade * 0.19

    def head_points(*ps):
        """Rotate local facial landmarks into this pose.

        Args:
            ps: Local outline vertices.

        Returns:
            Canvas coordinates of the landmarks.
        """
        return [rotated(head, p, tilt) for p in ps]

    def head_patch(ps, c):
        """Paint a patch in head-local coordinates.

        Args:
            ps: Local outline vertices.
            c: Fill color.
        """
        cel.polygon(head_points(*ps), c)

    head_patch(
        [
            (-20, 2),
            (-12, -7),
            (-11, -18),
            (-4, -12),
            (7, -14),
            (15, -6),
            (16, 3),
            (8, 10),
            (-2, 11),
            (-8, 7),
            (-15, 7),
        ],
        DEEP,
    )
    head_patch([(-19, 2), (-10, -3), (-5, -5), (-6, 2), (-13, 5)], GOLD)
    head_patch([(-12, -14), (-10, -23), (-5, -16), (-3, -10)], MINT)
    head_patch([(-7, -9), (1, -12), (7, -10), (5, -4), (-5, -1), (-10, -2)], EMBER)
    if action == "lose" or action == "hit" and frame in (1, 2):
        cel.line(head_points((-6, -4), (-3, -3), (1, -7)), INK, 2)
    else:
        head_patch([(-7, -7), (0, -9), (4, -7), (0, -3), (-5, -2)], LIME)
        cel.box(*head_points((-4, -6))[0], 2, 3, INK)
    for j in range(3):
        cel.line(head_points((6 + j * 3, -4), (4 + j * 3, 3)), GOLD if j == 0 else MINT)
    if action in ("attack", "win"):
        horn = [7, 13, 20, 11][frame]
        head_patch([(-12, 3), (-14 - horn, 0), (-17, 6)], SALT)
    if action == "heal":
        for j in range(2):
            spark(cel, x - 23 + j * 15, y - 23 - j * 5 - (frame % 3) * 2, 3 + frame % 2, LIME)
    return cel.image


def hem_heron_frame(action, frame, keys):
    """Paint one Hem Heron cel, from the back silhouette to the foreground.

    Args:
        action: Named action row, such as idle or attack.
        frame: Zero-based keyframe inside the action.
        keys: Named rig positions and angles for this exact pose.

    Returns:
        A transparent 128 × 128 RGBA cel.
    """
    cel = Paint()
    body = keys["body"]
    head = keys["head"]
    tilt = keys["tilt"]
    fan = keys["plumage_angle"]
    # Two jointed wading stilts, one can lift while the planted toes retain the foot line.
    for j, (hip_offset, heel) in enumerate([(-6, (58, 114)), (7, (83, 114))]):
        base = offset(body, hip_offset, 8)
        heel = offset(
            heel,
            -5 if action == "attack" else 0,
            -([0, 6, 11, 3][frame]) if j == 0 and action in ("idle", "heal", "win") else 0,
        )
        knee = offset(body, hip_offset + (8 if j == 0 else 11), 22 if action != "lose" else 9)
        cel.tapered([base, knee, offset(heel, 3, -4), heel], [3, 2, 1.5, 1], WINE if j == 0 else EMBER)
        cel.oval(knee, 2, 2, GOLD, INK)
        cel.line([offset(heel, 3, -2), heel, offset(heel, -11, 1)], INK, 2)
        cel.line([heel, offset(heel, -4, -2), offset(heel, -8, -2)], DUSK)

    def feather(pts, c, outline=INK):
        """Paint one folded feather around the body pivot.

        Args:
            pts: Local vertices in pixels.
            c: Fill color.
            outline: Optional outline color.
        """
        cel.polygon([rotated(body, p, fan) for p in pts], c, outline)

    feather(
        [(-16, -9), (-7, -14), (10, -22), (34, -28), (27, -18), (39, -19), (29, -9), (36, -9), (12, 8), (-5, 11)],
        TEAL,
    )
    feather([(-7, -6), (8, -15), (27, -21), (20, -14), (29, -15), (14, -6), (24, -8), (10, 1)], MINT, None)
    # Body is an origami messenger coat. Lower feathers are individual tapered pleats.
    cel.polygon(
        [
            offset(body, -22, -10),
            offset(body, -8, -13),
            offset(body, 10, -10),
            offset(body, 23, -5),
            offset(body, 17, 6),
            offset(body, 7, 12),
            offset(body, -7, 10),
            offset(body, -19, 3),
        ],
        IVORY,
    )
    for k in [2, 1, 0]:
        feather(
            [
                (-13 + k * 7, -7 + k),
                (-4 + k * 7, -11 + k),
                (18 + k * 7, -11 + k * 2),
                (9 + k * 7, -4 + k * 2),
                (-2 + k * 7, 5 + k),
            ],
            [SALT, MINT, JADE][k],
        )
        cel.line([rotated(body, (-6 + k * 7, -3 + k), fan), rotated(body, (9 + k * 7, -8 + k * 2), fan)], DUSK)
    feather([(5, -8), (21, -12), (15, -7), (3, -1)], EMBER, None)
    # S-curve articulates through two elbows; the bill tracks its own pitch.
    neck = [
        offset(body, -12, -2),
        offset(body, -23, -7),
        offset(body, -26, -16),
        offset(head, 12, 18),
        offset(head, 11, 9),
        offset(head, 3, 2),
    ]
    cel.tapered(neck, [8, 7, 5, 5, 4, 5], SALT)
    cel.tapered([offset(p, 1, 1) for p in neck], [3, 3, 2, 2, 2, 1], SHADE, None)
    cel.line([offset(p, -2, -1) for p in neck[1:4]], IVORY, 2)

    def head_points(*ps):
        """Rotate local facial landmarks into this pose.

        Args:
            ps: Local outline vertices.

        Returns:
            Canvas coordinates of the landmarks.
        """
        return [rotated(head, p, tilt) for p in ps]

    def head_patch(ps, c, outline=INK):
        """Paint a patch in head-local coordinates.

        Args:
            ps: Local outline vertices.
            c: Fill color.
            outline: Optional outline color.
        """
        cel.polygon(head_points(*ps), c, outline)

    head_patch(
        [(-9, 1), (-5, -8), (6, -10), (14, -7), (22, -10), (18, -5), (24, -6), (15, -1), (10, 4), (5, 7), (-4, 6)],
        DEEP,
    )
    head_patch([(0, -8), (5, -13), (10, -12), (23, -16), (17, -10), (8, -6)], EMBER)
    head_patch([(-9, 0), (-3, -5), (6, -6), (11, -3), (5, 1), (-2, 3)], SALT)
    length = 22 if action != "attack" else [17, 24, 25, 22][frame]
    head_patch([(-7, -1), (-length - 2, -1), (-length - 5, 1), (-9, 5), (-3, 4)], GOLD)
    cel.line(head_points((-length - 2, 1), (-8, 2)), INK)
    if action in ("lose", "heal") or action == "hit" and frame == 2:
        cel.line(head_points((-4, -3), (-1, -1), (2, -4)), INK, 2)
    else:
        cel.oval(head_points((-2, -3))[0], 2, 2, LIME, INK)
        cel.box(*head_points((-3, -4))[0], 1, 2, INK)
    cel.line(head_points((5, 3), (10, 2), (14, -1)), MINT)
    if action == "guard":
        feather([(-26, 2), (-29, -16), (-25, -42), (-17, -49), (-14, -34), (-10, -7), (-13, 3)], IVORY)
        cel.line([rotated(body, p, fan) for p in [(-22, -5), (-23, -26), (-18, -43)]], EMBER, 2)
    elif action == "heal":
        spark(cel, head[0] - 17, head[1] - 12, 3 + frame % 2, LIME)
    return cel.image


def long_mantle_frame(action, frame, keys):
    """Paint one Long Mantle cel, from the back silhouette to the foreground.

    Args:
        action: Named action row, such as idle or attack.
        frame: Zero-based keyframe inside the action.
        keys: Named rig positions and angles for this exact pose.

    Returns:
        A transparent 128 × 128 RGBA cel.
    """
    cel = Paint()
    crown = keys["crown"]
    skirt = keys["hem_spread"]

    crown_x, crown_y = crown
    # Crown rides on a high, hollow train; interior on both sides of narrow waist stays open.
    waist = (61 + skirt, 74 + skirt)
    left = (39 - skirt // 2, 113)
    right = (79 + skirt // 2, 112)
    for j, heel in enumerate([left, right]):
        knee = (heel[0] + (1 if j == 0 else 6), waist[1] + 20)
        limb(cel, offset(waist, -3 + j * 11, 0), knee, offset(heel, 3, -4), [4, 3, 2], WINE, RED)
        cel.polygon(
            [
                offset(heel, 0, -7),
                offset(heel, 4, -5),
                offset(heel, 4, 0),
                offset(heel, 1, 2),
                offset(heel, -6, 2),
                offset(heel, -10, 0),
            ],
            INK,
        )
    # Rear sleeve from outer elbow to fully articulated fabric fingers.
    rear = offset(crown, 24, 4)
    rear_elbow = (min(116, crown_x + 41), crown_y + 18)
    rear_hand = (min(119, crown_x + 44), 76 + skirt)
    if action in ("win", "heal"):
        rear_elbow = offset(rear, 12, -3)
        rear_hand = offset(rear_elbow, -4, -13)
    cel.tapered([rear, rear_elbow, rear_hand], [7, 7, 4], RED)
    for k in range(3):
        cel.tapered(
            [
                offset(rear_hand, k * 2 - 3, 0),
                offset(rear_hand, k * 3 - 3, 5),
                offset(rear_hand, k * 4 - 6, 10 - (k - 1) ** 2 * 2),
            ],
            [2, 1, 0],
            GOLD,
        )
    # Ragged wing-like train. Each panel has lapel, fold, selvedge and two-tone hem.
    tip = (min(121, crown_x + 53), 109 - skirt)
    ridge = offset(crown, 27, 14)
    cel.polygon(
        [
            offset(crown, -12, -3),
            offset(crown, 7, -9),
            offset(crown, 22, -5),
            ridge,
            offset(tip, -10, -17),
            tip,
            offset(tip, -14, -3),
            offset(tip, -24, 1),
            offset(tip, -30, -6),
            offset(tip, -37, -1),
            offset(waist, -3, -11),
            offset(waist, -14, -10),
        ],
        DEEP,
    )
    cel.polygon(
        [
            offset(crown, 9, -3),
            offset(crown, 18, 1),
            offset(tip, -4, -6),
            offset(tip, -16, -3),
            offset(tip, -25, -13),
            offset(ridge, -5, 7),
        ],
        TEAL,
    )
    cel.polygon(
        [
            offset(crown, 14, 1),
            offset(crown, 17, 1),
            offset(tip, -6, -8),
            offset(tip, -13, -8),
            offset(ridge, -3, 10),
        ],
        JADE,
        None,
    )
    cel.polygon(
        [offset(crown, 6, 7), offset(crown, 11, 8), offset(tip, -20, -9), offset(tip, -29, -14)], INK, None
    )
    cel.line(
        [
            offset(tip, -35, -6),
            offset(tip, -29, -10),
            offset(tip, -23, -5),
            offset(tip, -15, -8),
            offset(tip, -7, -6),
        ],
        LIME,
        2,
    )
    # Cape is open over the chest; long front tails move around a large pocket of negative space.
    front = offset(crown, -16, 4)
    sleeve = keys["sleeve"]
    hand = keys["front_hand"]
    flap = (33 - skirt, 104 + (skirt // 3))
    mid = offset(waist, -15, -9)
    cel.polygon(
        [
            front,
            offset(crown, -3, 0),
            offset(mid, 7, -1),
            mid,
            offset(flap, 6, -8),
            flap,
            offset(flap, -7, 2),
            offset(flap, -3, -7),
            offset(sleeve, -4, 4),
            offset(sleeve, -7, -2),
        ],
        TEAL,
    )
    cel.polygon(
        [
            front,
            offset(crown, -11, 7),
            offset(mid, -2, 1),
            offset(flap, -1, -4),
            offset(flap, -3, -4),
            offset(sleeve, -3, -3),
        ],
        MINT,
    )
    cel.line([offset(front, -1, 4), offset(sleeve, -4, 0), offset(flap, -3, -10)], IVORY)
    cel.polygon(
        [
            offset(crown, -4, 4),
            offset(crown, 5, 6),
            offset(waist, 6, -3),
            offset(waist, -4, 1),
            offset(waist, -9, -8),
        ],
        INK,
    )
    cel.polygon(
        [offset(crown, 1, 12), offset(crown, 4, 14), offset(waist, 2, -5), offset(waist, -1, -1)], EMBER, None
    )
    # Two chains of lockstitches follow the rear coat rather than drifting as effects.
    for j in range(5):
        q = ((ridge[0] * (5 - j) + tip[0] * j) / 5 - 6, (ridge[1] * (5 - j) + tip[1] * j) / 5)
        cel.line([q, offset(q, 1, 2)], MINT, 1)
    # Paired brass clasps and a stitched diagonal lapel on the high right shoulder.
    cel.polygon(
        [
            offset(crown, -13, -3),
            offset(crown, -2, 1),
            offset(crown, 9, -7),
            offset(crown, 24, -9),
            offset(crown, 18, 3),
            offset(crown, 3, 17),
            offset(crown, -7, 8),
        ],
        SHADE,
    )
    cel.polygon(
        [
            offset(crown, 1, 5),
            offset(crown, 13, -4),
            offset(crown, 21, -7),
            offset(crown, 14, 2),
            offset(crown, 2, 13),
        ],
        SALT,
        None,
    )
    for k in range(2):
        cel.oval(offset(crown, 2 + k * 5, 9 - k * 5), 2, 2, GOLD, INK)
    # Floating pleated mask: three horns, hollow profile, long cheek slats and slanted glowing eyes.
    tilt = keys["tilt"]

    def head_points(*p):
        """Rotate local facial landmarks into this pose.

        Args:
            p: Local outline vertices.

        Returns:
            Canvas coordinates of the landmarks.
        """
        return [rotated(crown, t, tilt) for t in p]

    def mask_patch(p, c, outline=INK):
        """Paint a patch in mask-local coordinates.

        Args:
            p: Local outline vertices.
            c: Fill color.
            outline: Optional outline color.
        """
        cel.polygon(head_points(*p), c, outline)

    mask_patch(
        [
            (-17, -8),
            (-20, -22),
            (-16, -19),
            (-9, -12),
            (-6, -24),
            (-2, -17),
            (2, -11),
            (9, -15),
            (17, -23),
            (13, -10),
            (7, -4),
            (-8, -2),
        ],
        WINE,
    )
    mask_patch([(-19, -21), (-11, -12), (-13, -7), (-16, -12)], EMBER, None)
    mask_patch([(-6, -23), (0, -13), (-2, -9)], GOLD, None)
    mask_patch([(8, -13), (15, -20), (11, -12), (4, -7)], EMBER, None)
    mask_patch(
        [
            (-18, -8),
            (-10, -12),
            (1, -13),
            (11, -10),
            (14, -5),
            (11, 1),
            (7, 2),
            (6, 9),
            (-1, 16),
            (-5, 9),
            (-9, 12),
            (-11, 5),
            (-17, 4),
            (-21, -1),
        ],
        INK,
    )
    mask_patch([(-18, -8), (-8, -10), (-13, -4), (-17, -2), (-11, 0), (-13, 5), (-20, 2), (-23, -1)], SALT)
    mask_patch(
        [
            (-7, -9),
            (4, -12),
            (11, -9),
            (2, -5),
            (-6, -1),
            (-2, 1),
            (8, -3),
            (5, 4),
            (-1, 7),
            (-3, 12),
            (-6, 9),
            (-8, 2),
        ],
        IVORY,
    )
    if action not in ("lose",):
        cel.line(head_points((-16, -4), (-13, -4), (-10, -2)), LIME, 2)
        cel.line(head_points((-6, -1), (-3, -3), (2, -4)), LIME, 2)
    else:
        cel.line(head_points((-16, -4), (-13, -2), (-11, -3)), RED)
    cel.line(head_points((-6, 2), (-6, 6), (-4, 8)), DUSK)
    # Outstretched hand unrolls into hooked needle fingers or closes to make a shield.
    limb(cel, front, sleeve, hand, [7, 6, 3], DEEP, JADE)
    cel.tapered([sleeve, hand], [4, 3], IVORY)
    for k in range(3):
        finger = keys["claw_length"]
        p = offset(hand, -1, -2 + k * 2)
        cel.tapered([p, offset(p, -finger * 0.6, 1 + k), offset(p, -finger, -2 + k * 3)], [2, 1, 0], SALT)
    if action == "guard":
        cel.polygon(
            [
                offset(hand, -6, -3),
                offset(hand, 6, -8),
                offset(sleeve, 4, 7),
                offset(sleeve, -2, 15),
                offset(hand, -9, 11),
            ],
            TEAL,
        )
        cel.line([offset(hand, -5, 1), offset(hand, 3, -4), offset(sleeve, -1, 9)], LIME, 2)
    if action == "heal":
        orb = offset(hand, -1, -10)
        spark(cel, *orb, 4 + frame % 3, LIME)
        spark(cel, orb[0] - 6, orb[1] + 4, 2, SALT)
    return cel.image


PAINTERS = {
    "neri": neri_frame,
    "kite_mite": kite_mite_frame,
    "hem_heron": hem_heron_frame,
    "long_mantle": long_mantle_frame,
}


def render_atlas(actor, channels):
    """Build the atlas in the same row and frame order the arena displays.

    Args:
        actor: One of the four registered sprite names.
        channels: Named per-action tracks. Each track has four keyed values.

    Returns:
        A 512 × 896 RGBA image ready to export.
    """
    atlas = Image.new("RGBA", (512, 896))
    for row, action in enumerate(ACTIONS):
        for frame in range(4):
            keys = {name: track[action][frame] for name, track in channels.items() if action in track}
            cel = PAINTERS[actor](action, frame, keys)
            atlas.paste(cel, (frame * 128, row * 128))
    return atlas


def main():
    """Write the selected atlases; by default regenerate all four runtime PNGs."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--actor", choices=PAINTERS, help="Render just this actor.")
    parser.add_argument("--output", type=Path, default=SOURCE_DIR.parent.parent / "frontend" / "art")
    args = parser.parse_args()
    tracks = json.loads((SOURCE_DIR / "poses.json").read_text(encoding="utf-8"))
    args.output.mkdir(parents=True, exist_ok=True)
    for actor in [args.actor] if args.actor else PAINTERS:
        render_atlas(actor, tracks[actor]).save(args.output / f"{actor}.png", optimize=True)


if __name__ == "__main__":
    main()
