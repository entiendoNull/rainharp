"""Fit Rimewatch's Dawn to Rainharp's right wrist in the traveller's bind space."""

from hashlib import sha256

import numpy as np
from motion import JOINTS, SHIN, THIGH, angles, body_clips, smooth, solve
from scipy.interpolate import PchipInterpolator
from scipy.spatial.transform import Rotation as R

GRIP = [0, -0.047, 0.035]
TIP = 1.14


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
                [TIP, 0.161, 0.103, -0.103, -0.192],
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
    for name, roots, q in body_clips():
        if name == "upwell":
            bare, _ = palm(roots, q)
        if name != "sweep":
            yield name, roots, q, None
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
                    (12, -4, -27, 14),
                    (13, 0, -19, 2),
                    (15, 0, -6, 0),
                    (19, 0, -6, 0),
                ]:
                    frame[j] = (angles(y * w, x * w, z * w) * R.from_quat(frame[j])).as_quat()
        if name == "upwell":
            held, _ = palm(roots, q)
            np.vstack([bare, held]).astype("<f4").tofile("assets/hand.bin")
        guard = name if name == "sweep" else "dawn-" + name
        yield guard, roots, q, armed(name, roots, q)


def armed(name, roots, q):
    # The sword follows the palm through every blend. Author its facing in
    # actor space so that the moving elbow doesn't drag its point off the beat.
    grip, rot = palm(roots, q)
    rest = [-39, 19, 62]
    if name == "sweep":
        frames = [0, 7, 10, 14, 18, 22, 27, 34]
        angles = [
            rest,
            [-110, -37, 32],
            [-89, -29, 24],
            [0, -9, 11],
            [88, 7, -4],
            [99, 18, -7],
            [47, 29, 25],
            rest,
        ]
    elif name == "upwell":
        frames = [0, 8, 18, 26, 38]
        angles = [rest, [-55, -18, 50], [-38, -63, 42], [-21, -42, 52], rest]
    elif name == "sidestep":
        frames = [0, 8, 16, 24]
        angles = [rest, [-96, 12, 32], [-71, 0, 39], rest]
    else:
        frames = [0, len(q) - 1]
        angles = [rest, rest]
    facing = R.from_euler("YXZ", PchipInterpolator(frames, angles)(np.arange(len(q))), degrees=True)
    tip = grip + facing.apply([0, 0, TIP])
    if name == "sweep":
        assert tip[14, 2] > 1.72 and abs(tip[14, 0]) < 0.02
        tip.astype("<f4").tofile("assets/tip.bin")
    assert tip[:, 1].min() > 0.06, (name, tip[:, 1].min())
    return (rot.inv() * facing).as_quat()
