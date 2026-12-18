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


def palm(roots, q, shoulder=6):
    rot = R.identity(len(q))
    point = roots.copy()
    for j in [0, 1, shoulder, shoulder + 1, shoulder + 2]:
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
            bare = roots.copy(), q.copy()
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
                    frame[j] = (
                        angles(y * w, x * w, z * w) * R.from_quat(frame[j])
                    ).as_quat()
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
                    frame[j] = mix(
                        R.from_quat(end[1][j]), R.from_quat(frame[j]), w
                    ).as_quat()
        if name == "upwell":
            held = roots.copy(), q.copy()
        yield "dawn-" + name, roots, q, held_keys(len(q))
    # The free hand bears the Veil while the blade stays low.
    roots = np.tile(end[0], (25, 1))
    q = np.tile(end[1], (25, 1, 1))
    _, chest = chest_pose(*end)
    block = shield_arm(chest)
    for i, frame in enumerate(q):
        w = smooth(i / 11)
        frame[12:15] = mix(R.from_quat(end[1][12:15]), block, w).as_quat()
    yield "brace", roots, q, held_keys(len(q))
    yield flinch(end)
    left = []
    for take in [shove(start, False), shove(end, True)]:
        left.append(palm(take[1], take[2], 12)[0])
        yield take
    np.vstack(left).astype("<f4").tofile("assets/veil.bin")
    at_rest = draw(start, end)
    yield at_rest
    yield from moving_draw(at_rest, strides)
    yield moving_cast(bare, held, at_rest[2], strides)
    yield cut(end, "sweep", side_keys)
    yield cut(end, "backhand", return_keys)
    yield cut(end, "finish", overhead_keys)
    yield cut(end, "spin", spin_keys)


def flinch(guard):
    # The shoulder gives first. Sink onto the rear boot as the head and
    # cape catch up, then lift back into the same guard.
    roots = np.tile(guard[0], (25, 1))
    q = np.tile(guard[1], (25, 1, 1))
    for f, frame in enumerate(q):
        hit = smooth(f / 5) * smooth((21 - f) / 14)
        sink = smooth(f / 9) * smooth((24 - f) / 13)
        lag = smooth((f - 3) / 6) * smooth((24 - f) / 11)
        roots[f] += [-0.047 * sink, -0.066 * sink, -0.085 * sink]
        for j, yaw, pitch, roll, w in [
            (0, -8, 0, 0, sink),
            (1, -21, -17, 12, hit),
            (2, 12, 14, -5, lag),
            (6, 8, 4, -11, lag),
            (7, 0, -13, 0, hit),
            (12, -9, -15, 18, hit),
            (13, 0, -32, 0, lag),
            (15, 0, 13, -7, lag),
            (19, 0, 13, -7, lag),
        ]:
            frame[j] = (
                angles(yaw * w, pitch * w, roll * w) * R.from_quat(frame[j])
            ).as_quat()
        hip = R.from_quat(frame[0])
        for side, j in ((-1, 3), (1, 9)):
            ankle = np.array([side * 0.14, 0.092, side * 0.153])
            delta = ankle - roots[f] - hip.apply([side * 0.117, -0.027, 0])
            thigh, shin, reached = solve(THIGH, SHIN, delta, [side * 0.19, 0, 1.0])
            assert np.linalg.norm(delta - reached) < 0.002
            frame[j : j + 3] = [
                (hip.inv() * thigh).as_quat(),
                (thigh.inv() * shin).as_quat(),
                (shin.inv() * angles(side * 10, 0)).as_quat(),
            ]
    grip, wrist = palm(roots, q)
    assert (grip + wrist.apply([0, 0, TIP]))[:, 1].min() > 0.1
    return "flinch", roots, q, held_keys(len(q))


def moving_cast(bare, held, draw_keys, strides):
    # A cast can interrupt any frame of the draw. Ease out of that exact
    # shoulder pose and back into it, meeting the same release at frame 18.
    tracks = [palm(*take)[0] for take in (bare, held)]
    poses, offsets, rotations = [], [], []
    for key, draw_pose in enumerate(draw_keys):
        roots, cast = bare if key < 22 else held
        take = cast.copy()
        if 0 < key < len(draw_keys) - 1:
            start = R.from_quat(draw_pose[1:15])
            for i, frame in enumerate(take):
                w = smooth(i / 9) * smooth((38 - i) / 10)
                frame[1:15] = mix(start, R.from_quat(frame[1:15]), w).as_quat()
                # Once the glove takes the sword, follow the draw around
                # the head before blending into the cast. A direct blend
                # sweeps the blade across the nape. Retrace on recovery.
                t = min(i, 38 - i)
                if 22 <= key < 43 and t < 16:
                    phase = key + (43 - key) * smooth(t / 14)
                    k = int(phase)
                    arms = R.from_quat(draw_keys[k : k + 2, 6:9].reshape(-1, 4))
                    reach = mix(arms[:3], arms[3:], phase - k)
                    frame[6:9] = mix(
                        reach, R.from_quat(frame[6:9]), smooth((t - 10) / 6)
                    ).as_quat()
        grip, _ = palm(roots, take)
        tracks.append(R.from_quat(take[:, 0]).inv().apply(grip - roots))
        blade = stowed(roots, take, "hero-jog") if key < 22 else held_keys(len(take))
        poses.append(take)
        offsets.append(blade[0])
        rotations.append(blade[1])

    # The legs supply the pelvis. Keep its three basis vectors and origin
    # once per stride sample so ward::palm can follow both animation clocks.
    for pace in ("gait", "jog", "run"):
        travel, pose = strides[pace]
        basis = R.from_quat(pose[:, 0]).as_matrix().transpose(0, 2, 1)
        tracks.append(np.concatenate([basis, travel[:, None]], 1).reshape(-1, 3))
    np.vstack(tracks).astype("<f4").tofile("assets/hand.bin")
    blade = np.vstack(offsets), np.vstack(rotations)
    return "cast-moving", np.tile(roots, (len(poses), 1)), np.vstack(poses), blade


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
        yield f"stride-{pace}", travel, pose, None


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
        if name == "mount":
            # The catch reaches its stop before the chest folds over the
            # saddle. Further counter-rotation would put Dawn through the hem.
            lean = np.minimum(lean, 19)
        pitch = R.from_euler(
            "XZ", np.column_stack((u * (8.5 - 0.52 * (lean - 4)), 8 * u)), degrees=True
        )
    if name in ("upwell", "sidestep"):
        weight = [
            smooth(t * 4.8) * smooth((1 - t) * 3.1) for t in np.linspace(0, 1, len(q))
        ]
        pitch = R.from_euler(
            "X",
            np.array(weight)[:, None] * (5 if name == "upwell" else 13),
            degrees=True,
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
    if hand is None:
        return [chest.inv() * upper, upper.inv() * lower, R.identity()]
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
    frame[6:9] = R.concatenate(
        arm(6, chest, goal, hand, [-0.035, -0.05, -1.0])
    ).as_quat()


def shield_arm(chest, load=0, drive=0):
    # Keep a little flex at full reach. Turn the palm out, thumb inward.
    wrist = [
        -0.043 + 0.07 * load,
        0.056 - 0.17 * load - 0.012 * drive,
        0.476 - 0.24 * load + 0.015 * drive,
    ]
    palm = angles(4, -149 + 22 * load - 3 * drive, 10) * angles(-122 + 17 * load, 0)
    return R.concatenate(arm(12, chest, wrist, palm, [0.39, -1.0, -0.1]))


def shove(rest, armed):
    # The simulation moves half a metre. Subtract that travel from each
    # boot's ground track, so the rear heel stays planted until take-off.
    roots, frames = [], []
    for t in range(27):
        travel = smooth((t - 2) / 12)
        load = smooth(t / 4) * (1 - smooth((t - 4) / 5))
        drive = smooth((t - 3) / 7) * (1 - smooth((t - 11) / 13))
        root = rest[0] + np.array(
            [
                -0.054 * load + 0.051 * drive,
                -0.084 * load - 0.112 * drive,
                -0.035 * load + 0.02 * drive,
            ]
        )
        rot = R.from_quat(rest[1])
        hip = angles(9 * load - 12 * drive, 5 * drive)
        chest = angles(18 * load - 18 * drive, 8 * drive - 5 * load, 4 * drive)
        rot[0] = hip * rot[0]
        rot[1] = rot[0].inv() * chest * R.from_quat(rest[1][0]) * rot[1]
        rot[2] = rot[1].inv() * rot[0].inv() * angles(0, 3 * drive)
        legs = []
        for side, j in [(-1, 3), (1, 9)]:
            step = smooth((t - 1) / 9) if side > 0 else smooth((t - 7) / 12)
            lift = np.sin(np.pi * step)
            boot = angles(side * (10 if armed else 6), 7 * lift)
            foot = np.array(
                [
                    side * (0.14 if armed else 0.066),
                    0.092 + 0.085 * lift,
                    side * (0.153 if armed else 0.045) + (step - travel) * 0.5 / 1.09,
                ]
            )
            offset = foot - rot[0].apply([side * 0.117, -0.027, 0])
            dx, _, dz = offset - root
            root[1] = min(root[1], offset[1] + np.sqrt(0.7308**2 - dx * dx - dz * dz))
            legs.append((side, j, offset, boot))
        for side, j, offset, boot in legs:
            a, b, reached = solve(THIGH, SHIN, offset - root, [side * 0.19, 0, 1.0])
            assert np.linalg.norm(root + reached - offset) < 0.0001
            rot[j : j + 3] = R.concatenate(
                [rot[0].inv() * a, a.inv() * b, b.inv() * boot]
            )
        chest = rot[0] * rot[1]
        raised = smooth(t / 6) * (1 if armed else 1 - smooth((t - 13) / 13))
        rot[12:15] = mix(rot[12:15], shield_arm(chest, load, drive), raised)
        if armed:
            hand = angles(-10 - 13 * drive, 22 - 9 * drive, 4)
            goal = [-0.063, -0.495, 0.124 - 0.14 * drive] - hand.apply(GRIP)
            carry = arm(6, chest, goal, hand, [-0.29, -0.08, -1.0])
            rot[6:9] = mix(rot[6:9], R.concatenate(carry), drive)
        for j in (15, 19, 23):
            rot[j] = angles(11 * drive - 8 * load, 5 * load - 6 * drive) * rot[j]
        roots.append(root)
        frames.append(rot.as_quat())
    roots, q = map(np.array, (roots, frames))
    assert np.allclose(roots[[0, -1]], rest[0])
    name = "dawn-shove" if armed else "shove"
    return name, roots, q, held_keys(len(q)) if armed else stowed(roots, q, name)


def draw(start, end):
    # A pause at the catch, lift the pommel beyond the shoulder, then
    # clear the braid before allowing the point to swing forwards.
    # Shoulder, elbow and wrist rotation vectors in degrees. Fit these
    # together, keeping the elbow on the same side of the sleeve through
    # the lift. Key 22 must meet the back catch before the hand takes over.
    marks = [0, 10, 16, 22, 26, 32, 36, 43, 50, 59]
    reach_keys = [
        [
            [17.505, 29.341, -34.12],
            [-40.108, -10.764, -76.517],
            [-20.08, -6.406, 19.121],
        ],
        [
            [70.717, 4.703, -28.501],
            [-30.08, -29.767, -122.661],
            [-42.735, -8.883, 46.798],
        ],
        [
            [127.932, -39.232, 46.981],
            [-1.521, -28.977, -135.083],
            [-42.079, 7.363, 86.525],
        ],
        [
            [116.418, -40.911, -25.836],
            [-36.794, -27.858, -90.998],
            [-80.917, 16.771, 5.719],
        ],
        [
            [74.318, -32.104, -70.262],
            [-97.932, -78.325, -33.46],
            [-77.321, -24.115, 5.946],
        ],
        [
            [6.312, 5.158, -78.504],
            [-88.68, -83.541, -29.176],
            [-15.276, -53.613, -34.958],
        ],
        [
            [-25.077, -10.794, -41.919],
            [-78.798, -77.485, 16.511],
            [27.087, -58.605, -11.164],
        ],
        [
            [-18.041, -13.697, -37.362],
            [-55.798, -56.569, 39.223],
            [54.313, -25.801, 21.39],
        ],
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
        # Open the shoulder after releasing the catch. The blade must clear
        # the plait even when the running cape lifts it away from the back.
        arc = smooth((i - 24) / 6) * smooth((36 - i) / 5)
        rot[6] = angles(20 * arc, 0) * rot[6]
        roots.append(root)
        q.append(rot.as_quat())
    roots, q = map(np.array, (roots, q))
    for j in [6, 7, 8]:
        joint = R.from_quat(q[:, j])
        assert joint.magnitude().max() < np.radians(167)
        assert (joint[1:] * joint[:-1].inv()).magnitude().max() < np.radians(32)
    pos, rot = stowed(roots, q, "draw")
    assert (
        np.linalg.norm(pos[22] - GRIP) < 0.001
        and R.from_quat(rot[22]).magnitude() < 0.001
    )
    pos[22:], rot[22:] = held_keys(len(q) - 22)
    return "unsling", roots, q, (pos, rot)


# Model space, Y up. Pelvis translation and yaw, chest yaw, pitch and
# bank, then shared grip offset from the shoulders and its two angles.
rest = [-0.011, 0.789, 0.026, 3, -18, 11, 3, -0.21, -0.47, 0.134, -10, -22]
# Plant before the blade arrives. The hips lead, then brake as the
# shoulders come through. The return cut rises from the opposite hip.
side_keys = {
    0: rest[:7],
    4: [-0.050, 0.747, -0.010, -8, -35, 7, -6],
    7: [-0.076, 0.708, -0.015, -16, -58, 6, -11],
    9: [-0.037, 0.704, 0.077, -7, -40, 12, -7],
    12: [0.043, 0.694, 0.220, 7, 23, 19, 5],
    15: [0.080, 0.672, 0.221, 17, 55, 25, 12],
    17: [0.080, 0.681, 0.174, 19, 61, 24, 10],
    20: [0.040, 0.714, 0.086, 10, 34, 21, 5],
    24: [-0.026, 0.757, 0.038, 1, -8, 14, -3],
    28: rest[:7],
}
return_keys = {
    0: rest[:7],
    4: [0.021, 0.728, 0.056, 11, 25, 18, 5],
    7: [0.078, 0.663, 0.091, 17, 57, 26, 10],
    9: [0.071, 0.673, 0.131, 9, 49, 23, 8],
    12: [0.037, 0.695, 0.172, -4, 23.75, 18, 2.56],
    15: [-0.036, 0.728, 0.119, -15, -38, 9, -6],
    17: [-0.072, 0.731, 0.066, -18, -52, 4, -10],
    20: [-0.053, 0.738, 0.033, -10, -42, 6, -8],
    24: [-0.021, 0.765, 0.019, -2, -28, 8, -2],
    28: rest[:7],
}
# One diagonal arc, read back up for the backhand. Delay the wrist
# behind the elbow on the way in, then let the arm open through the hit.
slash = [
    [7, 49, 52, -78, 74, -84, 42, 10],
    [9, 59, 61, -74, 64, -89, 43, 12],
    [12, 82, 78, -49, 27, -89, 45, 11],
    [15, 95, 69, 14, 12, -72, 46, 3],
    [17, 98, 67, 37, 12, -60, 46, -3],
]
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
    14: [0.103, 0.626, 0.229, -31, 32, 36, 11, 0.151, -0.177, 0.365, 26, -28],
    16: [0.102, 0.633, 0.215, -29, 42, 37, 13, 0.233, -0.228, 0.29, 56, -34],
    19: [0.052, 0.683, 0.14, -18, 34, 24, 8, 0.215, -0.256, 0.271, 68, -26],
    23: [-0.039, 0.763, 0.032, -5, 6, 9, -2, 0.019, -0.278, 0.26, 9, -11],
    28: rest,
}


# Load the rear leg, step into the cut, then let the blade carry the
# shoulders through a full revolution. Keep both yaw tracks unwrapped.
spin_keys = {
    0: rest[:7],
    6: [-0.015, 0.732, 0.015, -6, -28, 10, -2],
    10: [-.075, .655, -.092, -9, -15, 17, -4],
    13: [-.11, .595, -.18, -12, -18, 30, -7],
    15: [-.112, .607, -.216, -14, -21, 31, -8],
    18: [-.093, .745, -.18, -19, -25, 21, -6],
    20: [-.074, .878, -.129, -22, -30, 11, -4],
    21: [-.063, .991, -.097, -23, -32, 7, -4],
    22: [-.053, 1.104, -.062, -23, -36, 4, -4],
    23: [-.042, 1.188, -.031, -22, -40, 1, -3],
    24: [-.03, 1.244, .001, -21, -44, -3, -3],
    25: [-.018, 1.276, .03, -20, -48, -6, -4],
    26: [-.005, 1.281, .056, -19, -51, -9, -5],
    27: [.006, 1.256, .078, -18, -54, -10, -5],
    29: [.023, 1.181, .11, -16, -57, -8, -5],
    31: [.037, 1.116, .121, -13, -52, -3, -3],
    33: [.052, 1.058, .131, -10, -32, 6, -1],
    36: [.066, .958, .148, -3, 14, 23, 8],
    39: [.114, .799, .182, 38, 69, 33, 11],
    42: [.166, .699, .248, 105, 139, 37, 13],
    45: [.205, .662, .255, 180, 214, 36, 12],
    48: [.201, .617, .2, 257, 283, 36, 10],
    51: [.149, .545, .174, 326, 350, 45, 11],
    54: [.07, .456, .194, 363, 397, 56, 12],
    57: [.041, .414, .222, 375, 414, 63, 13],
    60: [.038, .424, .217, 374, 412, 60, 13],
    64: [.02, .512, .16, 370, 397, 48, 10],
    68: [-.01, .686, .058, 363, 374, 26, 5],
    72: [-.012, .769, .015, 360, 351, 12, 1],
    76: rest[:3] + [363, 342] + rest[5:7],
}


# Author the bend about one elbow axis. Shoulder sweep, elevation and
# humeral rotation set the hinge plane. Roll the forearm below the bend.
# The last two columns move the wrist across and towards the palm.
def arm_curve(keys, side, frames):
    keys = np.array(keys)
    angles = CubicSpline(keys[:, 0], keys[:, 1:], bc_type="clamped")(frames)
    sweep, lift, turn, bend, roll, tilt, curl = angles.T
    upper = R.from_euler("YZY", np.c_[sweep, side * lift, turn], degrees=True)
    lower = R.from_euler("XY", np.c_[-bend, roll], degrees=True)
    wrist = R.from_euler("XZ", np.c_[tilt, curl], degrees=True)
    return upper, lower, wrist


def spin_arms(guard):
    sword = [
        [0, 48, 14, -46, 42, 0, 63, 0],
        [5, 55, 24, -45, 50, -17, 52, 0],
        [10, 66, 26, -37, 61, -20, 49, -3],
        [14, 64, 34, -42, 74, -33, 47, -4],
        [18, 46, 39, -56, 83, -60, 39, -2],
        [21, 38, 51, -59, 88, -71, 37, 1],
        [24, 23, 68, -62, 86, -79, 35, 2],
        [27, 8, 73, -61, 71, -84, 40, 3],
        [29, 5, 78, -61, 58, -86, 45, 4],
        [31, 16, 84, -56, 49, -87, 46, 6],
        [33, 43, 87, -48, 39, -85, 39, 10],
        [36, 88.1, 75, -34.8, 27.5, -84.1, 38, 12],
        [39, 92, 80, 1, 21, -73, 38, 5],
        [42, 83, 87, 31, 19, -60, 41, -6],
        [45, 76, 80, 29, 36, -52, 45, -11],
        [48, 70, 68, 11, 51, -50, 45, -10],
        [51, 76, 72, 10, 34, -60, 40, -6],
        [54, 87, 78, 20, 16, -72, 31, -4],
        [57, 94, 86, 27, 12, -70, 31.7, -7],
        [60, 94, 85, 26, 13, -70, 32, -7],
        [64, 84, 75, 21, 19, -71, 36, -9],
        [68, 68, 50, -9, 28, -53, 43, -6],
        [72, 57, 28, -23, 34, -39, 51, -1],
        [76, 48, 14, -46, 42, 0, 63, 0],
    ]
    balance = [
        [0, -20, 12, 10, 27, 0, 1, -3],
        [10, -20, 27, 30, 55, 25, 2, -3],
        [17, -18, 45, 49, 49, 32, 2, -3],
        [24, -26, 61, 54, 40, 38, 5, -4],
        [30, 9, 73, 55, 28, 43, 5, -4],
        [36, 53, 83, 53, 18, 49, 1, -1],
        [40, 52, 77, 52, 20, 45, 5, 1],
        [45, 44, 75, 43, 35, 38, 4, 1],
        [49, 37, 72, 40, 39, 36, 4, 0],
        [54, 49, 71, 52, 24, 41, 12, 1],
        [58, 54, 66, 57, 15, 44, 15, 1],
        [63, 41, 58, 45, 19, 38, 6, 0],
        [70, 4, 21, 19, 29, 14, 4, -2],
        [76, -20, 12, 10, 27, 0, 1, -3],
    ]
    arms = []
    for side, j, keys in [(-1, 6, sword), (1, 12, balance)]:
        keys = np.array(keys)
        angles = CubicSpline(keys[:, 0], keys[:, 1:], bc_type="clamped")(np.arange(77))
        sweep, lift, turn, bend, roll, tilt, curl = angles.T
        upper = R.from_euler("YZY", np.c_[sweep, side * lift, turn], degrees=True)
        if side < 0:
            open_arm = [smooth((t - 61) / 7) * smooth((75 - t) / 7) for t in range(77)]
            upper = R.from_euler("Z", -16 * np.array(open_arm)[:, None], degrees=True) * upper
        lower = R.from_euler("XY", np.c_[-bend, roll], degrees=True)
        wrist = R.from_euler("XZ", np.c_[tilt, curl], degrees=True)
        start = R.from_quat(guard[j : j + 3])
        poses = []
        for t in range(77):
            weight = smooth(t / 5) * smooth((76 - t) / 10)
            chain = R.concatenate([upper[t], lower[t], wrist[t]])
            poses.append(mix(start, chain, weight).as_quat())
        arms.append(np.array(poses))
    return arms


# Rear foot pushes from the toe, left knee leads. Lift is measured at
# the toe. Let the lead boot roll down before starting the floor pivot.
def soles(*rows):
    rows = np.array(rows)
    return PchipInterpolator(rows[:, 0], rows[:, 1:])


spin_feet = [
    soles(
        # key, x, z, yaw, lift, heel
        (0, -.14, -.153, -10, 0, 0),
        (4, -.14, -.153, -10, 0, 0),
        (8, -.145, -.26, -10, .022, 23),
        (12, -.15, -.352, -10, 0, 26),
        (15, -.15, -.352, -10, 0, 29),
        (18, -.15, -.352, -10, .001, 27),
        (20, -.15, -.352, -10, .006, 44),
        (21, -.15, -.374, -10, .113, 52),
        (23, -.15, -.402, -10, .363, 68),
        (26, -.15, -.412, -9, .574, 81),
        (29, -.145, -.37, -7, .538, 82),
        (33, -.145, -.37, -5, .427, 79),
        (36, -.161, -.282, 1, .308, 74),
        (39, -.22, .029, 39, .219, 69),
        (42, -.085, .553, 104, .168, 50),
        (44, .307, .616, 155, .121, 51),
        (45, .456, .353, 183, .058, 46),
        (46, .432, .25, 210, .006, 47),
        (50, .322, -.041, 310, .014, 55),
        (51, .171, -.154, 333, .023, 69),
        (52, .018, -.302, 349, .032, 78),
        (53, -.104, -.391, 354, .031, 76),
        (55, -.186, -.452, 357, .016, 74),
        (60, -.186, -.452, 357, .016, 71),
        (63, -.187, -.289, 354, .049, 56),
        (66, -.14, -.153, 350, 0, 14),
        (76, -.14, -.153, 350, 0, 0),
    ),
    soles(
        (0, .14, .153, 10, 0, 0),
        (13, .14, .153, 10, 0, 0),
        (16, .139, .14, 9, .018, 6),
        (20, .117, .125, 7, .195, 19),
        (21, .11, .131, 6, .335, 22),
        (23, .09, .16, 6, .608, 27),
        (26, .087, .228, 6, .75, 29),
        (29, .102, .29, 8, .598, 23),
        (33, .132, .345, 10, .389, 19),
        (36, .165, .379, 17, .212, 16),
        (39, .178, .398, 42, 0, 15),
        (42, .178, .398, 100, 0, 19),
        (46, .178, .398, 203, .002, 33),
        (49, .212, .39, 295, .09, 29),
        (52, .211, .302, 368, 0, 11),
        (57, .211, .302, 403, 0, 16),
        (65, .211, .302, 386, 0, 11),
        (68, .19, .231, 377, .053, 12),
        (71, .14, .153, 370, 0, 0),
        (76, .14, .153, 370, 0, 0),
    ),
]


def pivot(t, side):
    x, z, yaw, lift, heel = spin_feet[int(side > 0)](t)
    toe = [0, -0.092, 0.143]
    boot = angles(yaw, heel)
    ankle = [x, 0.092 + lift, z] + angles(yaw, 0).apply(toe) - boot.apply(toe)
    # Keep the ball of the foot still as the heel comes round.
    if side > 0 and t < 49:
        plant = (.228, 0, .348)
        w = smooth((t-34)/5)*smooth((49-t)/3)
    elif side < 0 and t < 53:
        plant = (.307, 0, .034)
        w = smooth((t-45)/1)*smooth((51-t)/1)
    elif side > 0:
        plant = (.309, 0, .394)
        w = smooth((t-49)/3)*smooth((68-t)/3)
    else:
        plant = (-.193, 0, -.299)
        w = smooth((t-54)/1)*smooth((63-t)/3)
    delta = plant - ankle - boot.apply(toe)
    delta[1] = 0
    return ankle + w * delta, boot, yaw


def spin_leg(t, side, hip, heading, socket):
    foot, boot, toe = pivot(t, side)
    # Lead with the knee as the foot turns.
    pole = angles(heading + 0.74 * (toe - heading), 0).apply([side * 0.10, 0, 1])
    a, b, _ = solve(THIGH, SHIN, foot - socket, pole)
    thigh, shin = a.apply(THIGH), b.apply(SHIN)

    # A direction alone leaves the leg's roll undefined. Carry the knee
    # hinge through the turn so the tunic never twists against the pelvis.
    right = np.cross(thigh, shin)
    right /= np.linalg.norm(right)

    def frame(bone):
        up = -bone / np.linalg.norm(bone)
        return R.from_matrix(np.column_stack([right, up, np.cross(right, up)]))

    upper, lower = frame(thigh), frame(shin)
    return R.concatenate([hip.inv() * upper, upper.inv() * lower, lower.inv() * boot])


def follow_through(q, track, spinning):
    # Each link samples the shoulders a little later. A braking impulse
    # swings the fabric back across the spine after the feet have stopped.
    turns = track[:, 4]
    lean = track[:, 5]
    for t, frame in enumerate(q):
        w = smooth(t / 7) * smooth((len(q) - 1 - t) / 11)
        for start, count in [(15, 4), (19, 4), (23, 3)]:
            hair = start == 23
            for j in range(count):
                i = max(0, t - j * 2 - int(hair))
                lag = turns[i] - turns[max(0, i - 4)]
                older = turns[max(0, i - 6)] - turns[max(0, i - 10)]
                tilt = lean[i] - lean[max(0, i - 5)]
                flare = (0.32 * abs(lag) + 0.48 * tilt) * (1 if j == 0 else 0.24)
                if spinning:
                    flare += (
                        (4 if j == 0 else 2)
                        * smooth((i - 32) / 15)
                        * smooth((65 - i) / 14)
                    )
                if spinning and not hair:
                    # Pin the yoke against the shoulders, letting the loose hem flare.
                    if j == 0:
                        flare = 14 * np.tanh(flare / 14)
                    else:
                        flare *= 1.25
                sweep = (0.35 * lag - 0.22 * older) * (1 if j == 0 else 0.4)
                rot = angles(-lag * 0.13, flare, sweep * (1.19 if hair else 1))
                k = start + j
                frame[k] = (mix(R.identity(), rot, w) * R.from_quat(frame[k])).as_quat()


def overhead_grip(rot, chest, key, w):
    gx, gy, gz, az, el = key
    prop = angles(az, -el)
    lift = smooth((gy - 0.03) / 0.41)
    arch = smooth((el - 123) / 90)
    centre = chest.apply([0, 0.293, 0]) + [gx, gy, gz]
    hands = []
    for side, j in [(-1, 6), (1, 12)]:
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
    for _ in range(12):
        for _, shoulder, _, offset, _ in hands:
            d = centre + offset - shoulder
            centre -= d * max(0, 1 - 0.495 / np.linalg.norm(d))
    for j, shoulder, hand, offset, pole in hands:
        chain = arm(j, chest, centre + offset - shoulder, hand, pole)
        rot[j : j + 3] = mix(rot[j : j + 3], R.concatenate(chain), w)
    return rot


def cut(end, name, keys):
    # Keep moving through contact. The game adds the short pause only on a hit.
    heavy = name == "finish"
    returning = name == "backhand"
    spin = name == "spin"
    timing = (
        ([0, 8, 16, 28, 34, 41, 47, 52, 67], [0, 2, 5, 7, 9, 12, 16, 19, 28])
        if heavy
        else ([0, 8, 14, 20, 34], [0, 7, 12, 17, 28])
    )
    values = PchipInterpolator(list(keys), list(keys.values()))
    roots = []
    q = []
    frames = np.arange(77) if spin else np.interp(np.arange(timing[0][-1] + 1), *timing)
    track = values(frames)
    if spin:
        sword, balance = spin_arms(end[1])
    elif not heavy:
        load = np.array([smooth(f / 7) * smooth((28 - f) / 11) for f in frames])
        arc = frames.clip(7, 17)
        sword = arm_curve(slash, -1, 24 - arc if returning else arc)
    for t, f in enumerate(frames):
        x, y, z, twist, turn, bend, bank = track[t, :7]
        w = smooth(f / 4) * smooth((28 - f) / 5)

        root = np.array([x, y, z])
        hip = angles(twist, bend * 0.27, bank * 0.32)
        chest = angles(turn, bend, bank)
        rot = R.from_quat(end[1])
        rot[0] = hip
        rot[1] = hip.inv() * chest
        rot[2] = chest.inv() * angles(turn * 0.18, bend * 0.21, bank * 0.24)
        if spin:
            # Spot the enemy before the strike and again before the feet settle.
            look = 360 * smooth((t - 34) / 18)
            head = turn + np.clip(0.88 * (look - turn), -38, 38)
            rot[2] = chest.inv() * angles(head, bend * 0.38, bank * 0.23)
        step = smooth((f - 1) / 7) * smooth((28 - f) / 7)
        for side, j in [(-1, 3), (1, 9)]:
            socket = root + hip.apply([side * 0.117, -0.027, 0])
            if spin:
                rot[j : j + 3] = spin_leg(t, side, hip, twist, socket)
                continue
            foot = np.array([side * 0.14, 0.092, side * 0.153])
            if side > 0:
                foot += [0.068 * step, 0.06 * np.sin(np.pi * step), 0.206 * step]
            boot = angles(side * 10, 0)
            pole = np.array([side * 0.27, 0, 1.0])
            a, b, _ = solve(THIGH, SHIN, foot - socket, pole)
            rot[j : j + 3] = R.concatenate([hip.inv() * a, a.inv() * b, b.inv() * boot])
        for j in () if heavy or spin else (15, 19, 23):
            rot[j] = (
                angles(-0.56 * (turn + 18), w * (10 - bend * 0.42), -bank * 0.69)
                * rot[j]
            )
        if spin:
            rot[6:9] = R.from_quat(sword[t])
            rot[12:15] = R.from_quat(balance[t])
        elif heavy:
            rot = overhead_grip(rot, chest, track[t, 7:], w)
        else:
            chain = R.concatenate([joint[t] for joint in sword])
            rot[6:9] = mix(rot[6:9], chain, load[t])
            # The free arm opens away from the passing guard.
            reach = smooth((f - 6) / 9)
            if returning:
                reach = 1 - reach
            rot[12] = mix(rot[12], angles(-11, -32 + 69 * reach, 39 + 16 * reach), w)
            rot[13] = mix(rot[13], angles(0, -62 + 30 * reach, 5), w)
        if spin or heavy:
            settle = smooth(t / 4) * smooth((len(track) - 1 - t) / 5)
            rot = mix(R.from_quat(end[1]), rot, settle)
            root = end[0] * (1 - settle) + root * settle
        roots.append(root)
        q.append(rot.as_quat())
    roots, q = map(np.array, (roots, q))
    if spin or heavy:
        follow_through(q, track, spin)
    grip, wrist = palm(roots, q)
    tip = grip + wrist.apply([0, 0, TIP])
    hit = 36 if spin else 41 if heavy else 14
    assert tip[hit, 2] > 1.69 and abs(tip[hit, 0]) < 0.16, tip[hit]
    if heavy or spin:
        assert tip[:, 1].min() > 0.08, tip[:, 1].min()
        assert np.allclose(roots[[0, -1]], end[0])
        assert np.allclose(np.abs((q[[0, -1]] * end[1]).sum(axis=2)), 1.0)
    if spin:
        # The free hand must clear the head and stay behind it from contact
        # through the low pose, even as the chest turns past the hips.
        hand, glove = palm(roots, q, 12)
        hip = R.from_quat(q[:, 0])
        chest = hip * R.from_quat(q[:, 1])
        # Keep the enemy in sight through the leap. Only the follow-through
        # should take the shoulders substantially past the line of attack.
        head = chest * R.from_quat(q[:, 2])
        assert head[: hit + 1].apply([0, 0, 1])[:, 2].min() > 0.90
        for body in (hip, chest):
            facing = body.apply([0, 0, 1])
            yaw = np.unwrap(np.arctan2(facing[:, 0], facing[:, 2]))
            assert abs(np.degrees(yaw[: hit + 1])).max() < 60
            assert np.isclose(yaw[-1] - yaw[0], 2 * np.pi)
        # Measure the off hand relative to the facing at contact so its
        # counterbalance follows the turning torso through the low cut.
        facing = R.from_euler("Y", (yaw[hit] - yaw)[:, None])
        neck = roots + hip.apply([0, 0.202, 0]) + chest.apply([0, 0.406, 0])
        ends = np.r_[hit:43, 56:60]
        reach = facing.apply(hand - neck)[ends]
        assert reach[:, 1].min() > 0.15 and reach[:, 2].max() < -0.40, reach
        # The thumb runs along +Z and the stitched back of the left glove
        # faces +X at bind. The fist trails with the thumb edge up.
        assert glove[ends].apply([0, 0, 1])[:, 1].min() > 0.76
        assert (facing * glove)[ends].apply([1, 0, 0])[:, 0].max() < -0.67
        upper = chest * R.from_quat(q[:, 6])
        elbow = upper.apply(np.subtract(JOINTS[7][2], JOINTS[6][2]))
        assert elbow[hit:69, 1].max() < -0.13
        # Compare the palm and forearm directions as well as roll.
        forearm = np.subtract(JOINTS[8][2], JOINTS[7][2])
        local_grip = R.from_quat(q[6:68, 8]).apply(GRIP)
        assert (local_grip @ forearm).min() > 0.70 * np.linalg.norm(
            GRIP
        ) * np.linalg.norm(forearm)
        for j in (6, 7, 8, 12, 13, 14):
            delta = R.from_quat(q[1:, j]) * R.from_quat(q[:-1, j]).inv()
            assert np.degrees(delta.magnitude()).max() < 18, j
        knees = []
        boots = []
        for side, j in [(-1, 3), (1, 9)]:
            twist = 2 * np.arctan2(abs(q[:, j, 1]), abs(q[:, j, 3]))
            assert np.degrees(twist).max() < 45
            hinge = R.from_quat(q[4:72, j + 1]).apply([1, 0, 0])
            assert np.allclose(hinge, [1, 0, 0])
            thigh = hip * R.from_quat(q[:, j])
            shin = thigh * R.from_quat(q[:, j + 1])
            knee = roots + hip.apply([0.117 * side, -0.027, 0]) + thigh.apply(THIGH)
            foot = knee + shin.apply(SHIN)
            expected = [pivot(t, side)[0] for t in range(len(q))]
            assert np.max(np.linalg.norm(foot - expected, axis=1)) < 0.003
            knees.append(knee)
            boots.append(foot)
        assert np.linalg.norm(boots[0] - boots[1], axis=1).min() > 0.19
        assert min(k[:, 1].min() for k in knees) > 0.05
        axis = wrist.apply([0, 0, 1])
        delta = knees[1] - grip
        along = (delta * axis).sum(1).clip(-0.24, TIP)
        assert np.linalg.norm(delta - along[:, None] * axis, axis=1).min() > 0.16
        assert tip[57, 1] < 0.16 and grip[57, 1] < .25
    blade = held_keys(len(q))
    if not spin and not heavy:
        # Set the edge on the diagonal as the fingers close, keeping the
        # grip centre and the point fixed. Both cuts use the same plane.
        blade = blade[0], R.from_euler("z", -76 * load[:, None], degrees=True).as_quat()
        edge = (wrist * R.from_quat(blade[1])).apply([1, 0, 0])
        travel = tip[hit + 1] - tip[hit - 1]
        assert abs(edge[hit] @ travel) > 0.96 * np.linalg.norm(travel)
        across = tip[hit + 2] - tip[hit - 2]
        assert (1 if returning else -1) * across[1] > 0.50
        assert abs(across[0]) > 2.2
        # Keep the lead shoulder driving across the target and preserve
        # reach on the opening step against an approaching enemy.
        assert tip[hit, 2] > (1.88 if returning else 1.95)
        assert abs(grip[hit + 2, 0] - grip[hit - 2, 0]) > 0.65
        assert np.abs(R.from_quat(q[:, 1]).as_euler("YXZ", degrees=True)[:, 0]).max() < 45
    path = "tip" if name == "sweep" else name
    tip.astype("<f4").tofile(f"assets/{path}.bin")
    return name, roots, q, blade
