"""Fit Rimewatch's Dawn to Rainharp's right wrist in the traveller's bind space."""

from hashlib import sha256

import numpy as np
from motion import JOINTS, SHIN, THIGH, angles, body_clips, rotate, smooth, solve
from scipy.interpolate import CubicSpline, PchipInterpolator
from scipy.spatial.transform import Rotation as R

GRIP = [0, -0.064, 0.012]
TIP = 1.14
TILT = {"gait": 11, "jog": 22, "run": 32}


def blade(source, reduced, joint):
    from tailor import sample_colour

    assert (
        sha256(source.read_bytes()).hexdigest()
        == "3ae27ab2d80800ee6c23630dba2d1814f56a8ef1db3c34be0bc52c5ccae8c613"
    )
    model = np.load(reduced)
    x, y, z = model["positions"].T
    # Keep the outline and blue inlay of the fitted Rimewatch mesh.
    shape = np.column_stack(
        (
            x * 0.78,
            0.043 - y,
            np.interp(
                z,
                [-0.551, 0.238, 0.32, 0.467, 0.551],
                [TIP, 0.119, 0.063, -0.151, -0.240],
            ),
        )
    )
    colours = np.clip(sample_colour(model, source) ** 1.45 * [1.24, 1.26, 1.34], 0, 1)
    weights = np.zeros((len(x), joint + 1))
    weights[:, joint] = 1
    return (
        shape + JOINTS[8][2] + np.array(GRIP),
        model["normals"] * [1, -1, -1],
        colours,
        weights,
        model["index"],
    )


def palm(roots, q):
    rot = R.identity(len(q))
    point = roots.copy()
    for j in [0, 1, 6, 7, 8]:
        if j:
            point += rot.apply(np.subtract(JOINTS[j][2], JOINTS[JOINTS[j][1]][2]))
        rot = rot * R.from_quat(q[:, j])
    return point + rot.apply(GRIP), rot


def takes():
    strides = {}
    for name, roots, q in body_clips():
        if name.startswith("hero-"):
            # The harness weighs down the two folds below the yoke.
            for j in [16, 17, 20, 21]:
                q[:, j] = (angles(0, -6) * R.from_quat(q[:, j])).as_quat()
            strides[name[5:]] = (roots.copy(), q.copy())
        if name == "upwell":
            bare, _ = palm(roots, q)
        yield name, roots, q, stowed(roots, q, name)
        if name == "rest":
            start = roots[0].copy(), q[0].copy()
        # The feet hold the same wide stance between gestures. Let the
        # elbows open out and the weight come forward over the lead boot.
        if not name.startswith("hero-"):
            for i, frame in enumerate(q):
                t = i / (len(q) - 1)
                w = 1 if name == "rest" else 1 - smooth(t * 4.8) * smooth((1 - t) * 3.1)
                hip = R.from_quat(frame[0])
                roots[i] += np.array([-0.019, -0.053, 0.026]) * w
                for side, j in ((-1, 3), (1, 9)):
                    if name == "sidestep" and w < 1:
                        # Keep the authored foot arc during the dodge.
                        foot = hip * R.from_quat(frame[j])
                        leg = foot * R.from_quat(frame[j + 1])
                        target = (
                            foot.apply(THIGH)
                            + leg.apply(SHIN)
                            + hip.apply([side * 0.117, -0.027, 0])
                            + roots[i]
                            - np.array([-0.019, -0.053, 0.026]) * w
                        )
                    else:
                        target = np.array([side * 0.066, 0.092, side * 0.045])
                    target += np.array([side * 0.074, 0, side * 0.108]) * (
                        w if name == "sidestep" else 1
                    )
                    delta = target - roots[i] - hip.apply([side * 0.117, -0.027, 0])
                    thigh, shin, _ = solve(THIGH, SHIN, delta, [side * 0.19, 0, 1.0])
                    frame[j : j + 3] = [
                        (hip.inv() * thigh).as_quat(),
                        (thigh.inv() * shin).as_quat(),
                        (shin.inv() * angles(side * 10, 0)).as_quat(),
                    ]
                for j, y, x, z in [
                    (1, -19, 10, 3),
                    (2, 19, -9, -3),
                    (6, -9, -8, -18),
                    (7, 0, -36, -2),
                    (12, -4, -13, 6),
                    (13, 0, -12, 2),
                    (15, 0, -6, 0),
                    (19, 0, -6, 0),
                ]:
                    frame[j] = (angles(y * w, x * w, z * w) * R.from_quat(frame[j])).as_quat()
        # Dawn stays in the same fist. Aim the forearm, then set the
        # glove's roll about the hilt without changing the finger contact.
        if name == "rest":
            for i, frame in enumerate(q):
                guard(roots[i], frame, i / (len(q) - 1))
            end = roots[0].copy(), q[0].copy()
        else:
            for i, frame in enumerate(q):
                if name.startswith("hero-"):
                    frame[6:9] = end[1][6:9]
                    continue
                t = i / (len(q) - 1)
                w = smooth(t * 4.8) * smooth((1 - t) * 3.1)
                _, old = palm(roots[i : i + 1], q[i : i + 1])
                aim = angles(-36 - 20 * w, 12 - 73 * w if name == "upwell" else 12, 38)
                frame[8] = (R.from_quat(frame[8]) * old[0].inv() * aim).as_quat()
                for j in [6, 7, 8, 12, 13, 14]:
                    frame[j] = mix(R.from_quat(end[1][j]), R.from_quat(frame[j]), w).as_quat()
        if name == "upwell":
            held, _ = palm(roots, q)
            np.vstack([bare, held]).astype("<f4").tofile("assets/hand.bin")
        yield "dawn-" + name, roots, q, held_keys(len(q))
    # The free hand bears the Veil while the blade stays low.
    roots = np.tile(end[0], (25, 1))
    q = np.tile(end[1], (25, 1, 1))
    _, chest = chest_pose(*end)
    hand = angles(0, -71, -14)
    block = arm(12, chest, [-0.068, 0.064, 0.466] - hand.apply(GRIP), hand, [0.67, -1.0, -0.1])
    for i, frame in enumerate(q):
        w = smooth(i / 11)
        frame[12:15] = mix(R.from_quat(end[1][12:15]), R.concatenate(block), w).as_quat()
    yield "brace", roots, q, held_keys(len(q))
    at_rest = draw(start, end)
    yield at_rest
    yield from moving_draw(at_rest, strides)
    for heavy in [False, True]:
        yield cut(end, heavy)


def moving_draw(still, strides):
    # The upper and lower clips own disjoint channels. Exact samples each
    # at its own clock, so the legs keep the player's actual stride phase.
    _, roots, q, blade = still
    for pace, (travel, pose) in strides.items():
        tilt = TILT[pace]
        pitch = np.array([tilt * (1 - smooth(i / 22)) for i in range(len(q))])
        moving = q.copy()
        for i in range(len(q)):
            settle = smooth(i / 22) * smooth((44 - i) / 16)
            moving[i, 15:23] = mix(
                R.from_quat(pose[0, 15:23]), R.from_quat(q[i, 15:23]), settle
            ).as_quat()
        rotation = (
            R.from_quat(blade[1])
            * CARRY.inv()
            * R.from_euler("X", pitch[:, None], degrees=True)
            * CARRY
        ).as_quat()
        yield f"unsling-{pace}", roots, moving, (blade[0], rotation)
        yield f"legs-{pace}", travel, pose, None


def mix(a, b, u):
    return a * R.from_rotvec((a.inv() * b).as_rotvec() * u)


def held_keys(n):
    return np.tile(GRIP, (n, 1)), R.identity(n).as_quat()


def chest_pose(roots, q):
    hip = R.from_quat(q[..., 0, :])
    return roots + hip.apply([0, 0.202, 0]), hip * R.from_quat(q[..., 1, :])


ANCHOR = np.array([-0.236, 0.459, -0.187])
CARRY = R.from_euler("ZX", [32, 94], degrees=True) * angles(0, 0, 9)


def stowed(roots, q, name):
    # Counter the wrist exactly while Dawn rides on the mantle. Tilt the
    # lower catch out with the windblown cape at running speed.
    grip, wrist = palm(roots, q)
    centre, chest = chest_pose(roots, q)
    offset = wrist.inv().apply(centre + chest.apply(ANCHOR) - grip) + GRIP
    pitch = angles(0, TILT.get(name.removeprefix("hero-"), 0))
    if name in ("seat", "mount"):
        # The lower catch slides sideways as the rider lifts a leg.
        # Counter part of the torso lean to keep the blade on the wool.
        u = np.ones(len(q))
        if name == "mount":
            u = np.array([smooth((i - 22) / 47) for i in range(len(q))])
        lean = chest.as_euler("YXZ", degrees=True)[:, 1]
        pitch = R.from_euler(
            "XZ", np.column_stack((u * (8.5 - 0.52 * (lean - 4)), 8 * u)), degrees=True
        )
    if name in ("upwell", "sidestep"):
        weight = [smooth(t * 4.8) * smooth((1 - t) * 3.1) for t in np.linspace(0, 1, len(q))]
        pitch = R.from_euler(
            "X", np.array(weight)[:, None] * (5 if name == "upwell" else 13), degrees=True
        )
    return offset, (wrist.inv() * chest * pitch * CARRY).as_quat()


def arm(j, chest, goal, hand, pole):
    a, b = np.diff([JOINTS[k][2] for k in range(j, j + 3)], axis=0)
    upper, lower, reached = solve(a, b, goal, pole)
    assert np.linalg.norm(reached - goal) < 0.001, (j, goal, reached)

    def align(ref, bone, target):
        return rotate(ref.apply(bone), target.apply(bone)) * ref

    # Distribute twist through the sleeve as in Rimewatch's seated rig.
    upper = align(chest, a, upper)
    lower = align(upper, b, lower)
    forearm = align(hand, b, lower)
    roll = (lower.inv() * forearm).as_rotvec() @ (b / np.linalg.norm(b))
    upper = upper * R.from_rotvec(0.32 * roll * a / np.linalg.norm(a))
    lower = lower * R.from_rotvec(0.73 * roll * b / np.linalg.norm(b))
    return [chest.inv() * upper, upper.inv() * lower, lower.inv() * hand]


def guard(root, frame, phase):
    # Let the upper arm hang from the shoulder. A soft elbow carries the
    # hand clear of the coat, with the point breathing just above the paving.
    _, chest = chest_pose(root, frame)
    breath = np.sin(2 * np.pi * phase)
    hand = angles(-10 + 1.4 * breath, 22 - 1.8 * breath, 4)
    goal = [-0.063, -0.495 + 0.006 * breath, 0.124 + 0.009 * breath] - hand.apply(GRIP)
    frame[6:9] = R.concatenate(arm(6, chest, goal, hand, [-0.035, -0.05, -1.0])).as_quat()


def draw(start, end):
    # A pause at the catch, lift the pommel beyond the shoulder, then
    # clear the braid before allowing the point to swing forwards.
    # Shoulder, elbow and wrist rotation vectors in degrees. Fit these
    # together, keeping the elbow on the same side of the sleeve through
    # the lift. Key 22 must meet the back catch before the hand takes over.
    marks = [0, 10, 16, 22, 26, 32, 36, 43, 50, 59]
    reach_keys = [
        [[17.505, 29.341, -34.12], [-40.108, -10.764, -76.517], [-20.08, -6.406, 19.121]],
        [[70.717, 4.703, -28.501], [-30.08, -29.767, -122.661], [-42.735, -8.883, 46.798]],
        [[127.932, -39.232, 46.981], [-1.521, -28.977, -135.083], [-42.079, 7.363, 86.525]],
        [[116.418, -40.911, -25.836], [-36.794, -27.858, -90.998], [-80.917, 16.771, 5.719]],
        [[74.318, -32.104, -70.262], [-97.932, -78.325, -33.46], [-77.321, -24.115, 5.946]],
        [[6.312, 5.158, -78.504], [-88.68, -83.541, -29.176], [-15.276, -53.613, -34.958]],
        [[-25.077, -10.794, -41.919], [-78.798, -77.485, 16.511], [27.087, -58.605, -11.164]],
        [[-18.041, -13.697, -37.362], [-55.798, -56.569, 39.223], [54.313, -25.801, 21.39]],
    ]
    path = [
        R.from_quat(start[1][6:9]).as_rotvec(),
        *np.radians(reach_keys),
        R.from_quat(end[1][6:9]).as_rotvec(),
    ]
    curve = CubicSpline(marks, path, bc_type="clamped")
    roots = []
    q = []
    for i in range(60):
        reach = smooth(i / 22)
        stance = smooth((i - 12) / 46)
        root = start[0] + (end[0] - start[0]) * stance
        rot = mix(R.from_quat(start[1]), R.from_quat(end[1]), stance)
        turn = reach * (1 - smooth((i - 22) / 29))
        rot[1] = rot[1] * angles(14 * turn, -5 * turn)
        rot[2] = rot[2] * angles(-11 * turn, 4 * turn)
        rot[6:9] = R.from_rotvec(curve(i))
        roots.append(root)
        q.append(rot.as_quat())
    roots, q = map(np.array, (roots, q))
    for j in [6, 7, 8]:
        joint = R.from_quat(q[:, j])
        assert joint.magnitude().max() < np.radians(167)
        assert (joint[1:] * joint[:-1].inv()).magnitude().max() < np.radians(32)
    pos, rot = stowed(roots, q, "draw")
    assert np.linalg.norm(pos[22] - GRIP) < 0.001 and R.from_quat(rot[22]).magnitude() < 0.001
    pos[22:], rot[22:] = held_keys(len(q) - 22)
    return "unsling", roots, q, (pos, rot)


# Model space, Y up. Pelvis translation and yaw, chest yaw, pitch and
# bank, then shared grip offset from the shoulders and its two angles.
rest = [-0.011, 0.789, 0.026, 3, -18, 11, 3, -0.21, -0.47, 0.134, -10, -22]
join = [0.052, 0.725, 0.123, -19, 34, 14, 7, 0.206, -0.28, 0.27, 68, -19]
side_keys = {
    0: rest,
    4: [-0.041, 0.785, -0.017, 8, -24, 6, -6, -0.20, -0.26, 0.24, -45, 23],
    7: [-0.076, 0.742, -0.029, 15, -40, 9, -9, -0.245, -0.17, 0.23, -83, 36],
    9: [-0.028, 0.721, 0.025, 2, -33, 10, -8, -0.186, -0.12, 0.315, -77, 23],
    12: [0.036, 0.736, 0.117, -22, 6, 13, 1, 0.014, -0.13, 0.45, -2, 4],
    15: [0.072, 0.704, 0.155, -26, 43, 16, 10, 0.227, -0.254, 0.26, 81, -14],
    17: join,
    20: [0.023, 0.746, 0.079, -11, 12, 9, 4, 0.115, -0.27, 0.33, 38, -14],
    24: [-0.04, 0.783, 0.017, 0, -6, 6, -3, -0.122, -0.32, 0.305, 10, -12],
    28: rest,
}
overhead_keys = {
    0: rest,
    2: [-0.035, 0.689, 0.048, -8, 18, 18, 4, 0.135, -0.19, 0.285, 43, 24],
    4: [-0.077, 0.729, 0.011, 6, 8, 3, -4, 0.065, 0.136, 0.303, 24, 93],
    5: [-0.064, 0.747, 0.018, 9, 3, -6, -6, -0.051, 0.393, 0.233, 23, 142],
    6: [-0.048, 0.766, 0.023, 7, -5, -11, -7, -0.091, 0.508, 0.097, 30, 187],
    7: [-0.024, 0.775, 0.043, 2, -10, -13, -6, -0.11, 0.526, 0.063, 36, 224],
    8: [0.005, 0.77, 0.061, -6, -8, -9, -5, -0.104, 0.524, 0.096, 33, 211],
    9: [0.022, 0.747, 0.081, -14, -3, -3, -1, -0.089, 0.469, 0.183, 15, 173],
    10: [0.044, 0.716, 0.129, -21, 3, 8, 2, -0.049, 0.272, 0.314, 12, 109],
    11: [0.064, 0.694, 0.161, -25, 7, 17, 5, -0.019, 0.158, 0.393, 7, 51],
    12: [0.082, 0.669, 0.188, -26, 12, 26, 6, 0.024, 0.004, 0.442, 2, 5],
    14: [0.095, 0.645, 0.203, -27, 24, 34, 8, 0.119, -0.192, 0.373, 19, -26],
    16: [0.087, 0.654, 0.192, -23, 31, 34, 8, 0.18, -0.265, 0.332, 38, -33],
    19: [0.045, 0.702, 0.133, -14, 23, 19, 4, 0.152, -0.286, 0.29, 34, -26],
    23: [-0.039, 0.763, 0.032, -5, 6, 9, -2, 0.019, -0.278, 0.26, 9, -11],
    28: rest,
}


def cut(end, heavy):
    # Rimewatch's hips and planted step. Only the overhead lift brings the
    # left hand to the hilt. Hold that lift until seven ticks before contact.
    keys = overhead_keys if heavy else side_keys
    timing = (
        ([0, 8, 16, 34, 41, 46, 54, 67], [0, 2, 5, 7, 12, 12, 16, 28])
        if heavy
        else ([0, 8, 14, 17, 34], [0, 7, 12, 15, 28])
    )
    values = PchipInterpolator(list(keys), list(keys.values()))
    roots = []
    q = []
    for f in np.interp(np.arange(timing[0][-1] + 1), *timing):
        x, y, z, twist, turn, bend, bank, gx, gy, gz, az, el = values(f)
        w = smooth(f / 4) * smooth((28 - f) / 5)
        root = np.array([x, y, z])
        hip = angles(twist, bend * 0.27, bank * 0.32)
        chest = angles(turn, bend, bank)
        rot = R.from_quat(end[1])
        rot[0] = hip
        rot[1] = hip.inv() * chest
        rot[2] = chest.inv() * angles(turn * 0.18, bend * 0.21, bank * 0.24)
        step = smooth((f - 1) / 7) * smooth((28 - f) / 7)
        for side, j in [(-1, 3), (1, 9)]:
            foot = np.array([side * 0.14, 0.092, side * 0.153])
            if side > 0:
                foot += [0.068 * step, 0.06 * np.sin(np.pi * step), 0.206 * step]
            a, b, _ = solve(
                THIGH,
                SHIN,
                foot - root - hip.apply([side * 0.117, -0.027, 0]),
                [side * 0.27, 0, 1.0],
            )
            rot[j : j + 3] = R.concatenate(
                [hip.inv() * a, a.inv() * b, b.inv() * angles(side * 10, 0)]
            )
        for j in (15, 19, 23):
            rot[j] = angles(-0.56 * (turn + 18), w * (10 - bend * 0.42), -bank * 0.69) * rot[j]
        prop = angles(az, -el)
        lift = smooth((gy - 0.03) / 0.41)
        arch = smooth((el - 123) / 90)
        centre = chest.apply([0, 0.293, 0]) + [gx, gy, gz]
        hands = []
        for side, j in [(-1, 6), (1, 12)]:
            if side > 0 and not heavy:
                # The free arm counterbalances the turn and opens on the follow-through.
                reach = smooth((f - 6) / 9)
                rot[12] = mix(rot[12], angles(-11, -32 + 69 * reach, 39 + 16 * reach), w)
                rot[13] = mix(rot[13], angles(0, -62 + 30 * reach, 5), w)
                continue
            shoulder = chest.apply([side * 0.195, 0.293, 0])
            hand = prop * angles(0, 0, -side * 44)
            offset = prop.apply([0, 0, -side * 0.051]) - hand.apply(GRIP)
            pole = chest.apply(
                [
                    side * (0.96 - 0.12 * lift),
                    -0.79 + 0.72 * lift,
                    -0.23 + 1.23 * lift - (0.61 * arch if side < 0 else 0),
                ]
            )
            hands.append((j, shoulder, hand, offset, pole))
        for _ in range(12 if heavy else 1):
            for _, shoulder, _, offset, _ in hands:
                d = centre + offset - shoulder
                centre -= d * max(0, 1 - 0.495 / np.linalg.norm(d))
        for j, shoulder, hand, offset, pole in hands:
            chain = arm(j, chest, centre + offset - shoulder, hand, pole)
            rot[j : j + 3] = mix(rot[j : j + 3], R.concatenate(chain), w)
        roots.append(root)
        q.append(rot.as_quat())
    roots, q = map(np.array, (roots, q))
    grip, wrist = palm(roots, q)
    tip = grip + wrist.apply([0, 0, TIP])
    hit = 41 if heavy else 14
    assert tip[hit, 2] > 1.69 and abs(tip[hit, 0]) < 0.16, tip[hit]
    tip.astype("<f4").tofile("assets/finish.bin" if heavy else "assets/tip.bin")
    return "finish" if heavy else "sweep", roots, q, held_keys(len(q))
