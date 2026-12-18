"""Wind travels down the loose half of the riding cape, then across the border."""

import numpy as np
from glove import FIRST, HINGES
from scipy.spatial.transform import Rotation as R

# Each helper pivots in an existing fold. At rest it follows its parent exactly.
START = FIRST + len(HINGES)
PERIOD = 480
FOLDS = [
    ("Ripple.R", 17, np.array([-0.183, 0.993, -0.192])),
    ("Border.R", 18, np.array([-0.139, 0.805, -0.226])),
    ("Corner.R", 18, np.array([-0.258, 0.805, -0.24])),
    ("Curl.R", START + 1, np.array([-0.139, 0.677, -0.267])),
    ("Tip.R", START + 2, np.array([-0.258, 0.740, -0.236])),
    ("Curl.L", 22, np.array([0.146, 0.683, -0.265])),
]


def bind(points, weights):
    # Use the same continuous weights for wool, piping and embroidery.
    w = np.pad(weights, ((0, 0), (0, START + len(FOLDS) - weights.shape[1])))
    x = abs(points[:, 0])

    def fade(a, b):
        t = ((x - a) / (b - a)).clip(0, 1)
        return t * t * (3 - 2 * t)

    # Follow the angled seam and let the free panel move all the way
    # to the slit. The sword side still drapes over the saddle.
    border = points[:, 1] - 0.105 * np.clip((x - 0.158) / 0.15, 0, 1)
    lip = np.clip((0.706 - border) / 0.137, 0, 1)
    free = fade(0.036, 0.148)
    free += (1 - free) * lip * 0.48
    edge = fade(0.148, 0.313)
    w[:, START] = w[:, 17] * free
    w[:, START + 1] = w[:, 18] * free * (1 - edge)
    w[:, START + 2] = w[:, 18] * free * edge
    w[:, 17:19] *= 1 - free[:, None]
    under_sword = fade(0.036, 0.125) * (1 - 0.45 * edge)
    for i, (_, parent, _) in enumerate(FOLDS[3:], START + 3):
        blend = lip * under_sword if parent == 22 else lip
        w[:, i] = w[:, parent] * blend
        w[:, parent] -= w[:, i]
    assert ((w > 0).sum(axis=1) <= 4).all()
    return w


def wind(seat=None):
    # A periodic pressure field with a slower envelope. Each fold samples
    # the same gust later, with less damping at the free corner.
    t = np.linspace(0, 2 * np.pi, PERIOD + 1 if seat is None else 61)
    for delay, lift, curl, swing, flutter in [
        (0, 5, 8, 3, 0),
        (3, 6, 11, 3.5, 0),
        (5, 12, 19, 9, 0),
        (7, 17, 22, 5, 0.44),
        (10, 22, 28, 8, 0.55),
        (4, 14, 19, -5, 0.40),
    ]:
        # Both gait clips carry the same wave through a change of pace.
        # One cycle per stride keeps the edge in time as Rowan slows.
        if seat is not None:
            amount = {"seat-rest": 0, "seat-trot": 0.23, "seat-fast": 0.63}[seat]
            phase = t - delay * 0.22
            pitch = lift + curl * (0.72 * np.sin(phase) + flutter * np.sin(2 * phase))
            roll = swing * np.sin(phase - 1.1)
            yaw = -swing * (0.4 + 0.5 * np.cos(phase))
            yield R.from_euler("YXZ", amount * np.c_[yaw, pitch, roll], degrees=True).as_quat()
            continue
        u = t - delay * 2 * np.pi / PERIOD
        strength = 0.69 + 0.21 * np.sin(3 * u) + 0.1 * np.sin(7 * u - 1.4)
        pulse = strength * (
            np.sin(17 * u + 1.3 * np.sin(5 * u))
            + 0.42 * np.sin(29 * u + 0.8)
            + 0.22 * np.sin(41 * u - 0.4)
        )
        cross = (
            0.56 * np.sin(9 * u - 1.2)
            + 0.27 * np.cos(14 * u)
            + 0.17 * np.sin(24 * u + 0.3)
        )
        # A shorter wave travels along the stitched edge. Ease the
        # peaks so overlapping gusts don't flip the border inside out.
        if flutter:
            pulse += flutter * strength * np.sin(27 * u + 0.9 * np.sin(4 * u))
            pulse = 1.4 * np.tanh(pulse / 1.4)
        pitch = lift + curl * pulse
        roll = swing * (1.18 * cross - 0.38 - 0.09 * pulse)
        yaw = -swing * (0.34 * strength + 0.48 * np.cos(17 * u) + 0.33 * cross)
        yield R.from_euler("YXZ", np.c_[yaw, pitch, roll], degrees=True).as_quat()
