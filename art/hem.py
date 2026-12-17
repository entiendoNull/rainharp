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
]


def bind(points, weights):
    # Use the same continuous weights for wool, piping and embroidery.
    w = np.pad(weights, ((0, 0), (0, START + len(FOLDS) - weights.shape[1])))
    x = -points[:, 0]

    def fade(a, b):
        t = ((x - a) / (b - a)).clip(0, 1)
        return t * t * (3 - 2 * t)

    free = fade(0.036, 0.148)
    edge = fade(0.148, 0.313)
    w[:, START] = w[:, 17] * free
    w[:, START + 1] = w[:, 18] * free * (1 - edge)
    w[:, START + 2] = w[:, 18] * free * edge
    w[:, 17:19] *= 1 - free[:, None]
    assert ((w > 0).sum(axis=1) <= 4).all()
    return w


def wind():
    # A periodic pressure field with a slower envelope. Each fold samples
    # the same gust later, with less damping at the free corner.
    t = np.linspace(0, 2 * np.pi, PERIOD + 1)
    for delay, lift, curl, swing in [(0, 5, 8, 3), (3, 6, 8, 2.8), (5, 14, 21, 10)]:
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
        pitch = lift + curl * pulse
        roll = swing * (1.18 * cross - 0.38 - 0.09 * pulse)
        yaw = -swing * (0.34 * strength + 0.48 * np.cos(17 * u) + 0.33 * cross)
        yield R.from_euler("YXZ", np.c_[yaw, pitch, roll], degrees=True).as_quat()
