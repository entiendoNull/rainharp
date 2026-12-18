"""Bake the traveller's braid over the collar and to the left of Dawn."""

import numpy as np
from motion import JOINTS
from scipy.spatial.transform import Rotation as R


def spread(name, count):
    # The lower catch slides left as the rider mounts. Let the plait
    # settle down the middle again once the sword clears the shoulder.
    key = np.arange(count)
    if name.startswith("seat-"):
        return 24
    if name.startswith("mount-"):
        u = np.clip((key - 12) / 35, 0, 1)
        return 11 + 13 * u**2 * (3 - 2 * u)
    if name.startswith("unsling") or name == "cast-moving":
        if name == "cast-moving":
            key //= 39  # One full cast per interrupted draw pose.
        u = np.clip((key - 33) / 23, 0, 1)
        return 11 * (1 - u**2 * (3 - 2 * u))
    if name.startswith("dawn-") or name in (
        "brace",
        "flinch",
        "sweep",
        "backhand",
        "finish",
        "spin",
    ):
        return 0
    return 11


def panels(q, wool):
    # Skin only the upper cape, in chest space. The hem's wind bones are
    # below the braid on the opposite side.
    points, _, _, weights, _ = wool
    x, y, z = points.T
    keep = (y > 0.95) & (y < 1.375) & (z < -0.04) & (abs(x) < 0.246)
    p, w = points[keep], weights[keep]
    out = np.broadcast_to(p, (len(q), *p.shape)).copy()
    for start in (15, 19):
        rot = R.identity(len(q))
        anchor = np.tile(JOINTS[start][2], (len(q), 1))
        for i in range(start, start + 4):
            origin = np.array(JOINTS[i][2])
            if i > start:
                anchor = anchor + rot.apply(origin - JOINTS[i - 1][2])
            rot = rot * R.from_quat(q[:, i])
            mask = w[:, i] > 0
            moved = (p[mask] - origin) @ rot.as_matrix().transpose(0, 2, 1)
            out[:, mask] += (anchor[:, None] + moved - p[mask]) * w[mask, i, None]
    return out


def settle(points, roll):
    # In the plane of the swinging plait, find the shallowest tangent
    # that clears the folds under the free end. Include the gold binding.
    a = np.radians(roll)[:, None]
    x, y, z = points.transpose(2, 0, 1)
    lateral = x * np.cos(a) + y * np.sin(a)
    down = x * np.sin(a) - y * np.cos(a)
    dist = np.hypot(down, z)
    # Centreline of the last 224 mm relative to Braid.2 (traveller.hair).
    u = dist.clip(0, 0.224) / 0.224
    normal = 0.027 - 0.071 * u - 0.004 * np.sin(np.pi * u)
    across = lateral - (0.013 + 0.010 * u)
    radius = 0.041
    pad = np.sqrt(np.maximum(0, radius**2 - across**2)) + normal
    angle = np.arctan2(-z, down) + np.arcsin((pad / np.maximum(dist, 0.001)).clip(-1, 1))
    under = (abs(across) < radius) & (dist < 0.24) & (down > 0.065)
    pitch = np.where(under, angle, -1.0).max(axis=1)
    # Ease into and out of a lifted fold without smoothing through it.
    smooth = np.convolve(np.pad(pitch, 2, mode="edge"), [1, 2, 3, 2, 1], "valid") / 9
    return np.maximum(pitch, smooth)


def casting_stride(q, wool):
    # During a moving spell, the stride owns the last link. Fit it to
    # the fold below the lowest position of Braid.2 during the draw.
    q = q.copy()
    pitch = settle(panels(q, wool) - [0.05, 1.333, -0.253], np.full(len(q), 8))
    # The upper links already supply at least four degrees of pitch.
    angles = np.column_stack((np.full(len(q), 4), np.degrees(pitch) - 4))
    q[:, 25] = R.from_euler("ZX", angles, degrees=True).as_quat()
    return q


def drape(name, q, wool):
    q = q.copy()
    parent = R.from_quat(q[:, 2])
    root = np.subtract(JOINTS[23][2], JOINTS[2][2])
    pos = parent.apply(root) + JOINTS[2][2]
    x, y, _ = pos.T
    side = spread(name, len(q))
    rider = np.clip((np.asarray(side) - 11) / 13, 0, 1)
    lift = R.from_quat(q[:, 19]).as_rotvec(degrees=True)[:, 0]
    if name == "cast-moving":
        lift[:] = 32

    # Guide the two upper links over the collar and shoulder. The mantle
    # tapers towards the rider's left. A turned head exposes the high seam.
    drop = np.maximum(0, 1.595 - y)
    seam = 0.6 * np.maximum(0, abs(x) - 0.03)
    collar = 0.176 + 0.37 * drop + 0.21 * abs(x) + seam
    yoke = 0.233 + 0.18 * drop + 0.12 * abs(x) + seam - 0.017 * rider
    yoke += 0.00105 * np.maximum(0, lift - 12)
    for j, (roll, target) in enumerate(((side - x * 360, collar), (side - x * 80, yoke)), 23):
        trail, _, swing = R.from_quat(q[:, j]).as_rotvec(degrees=True).T
        link = np.subtract(JOINTS[j + 1][2], JOINTS[j][2])
        bend = np.arcsin(np.clip((target + pos[:, 2]) / np.linalg.norm(link), -0.92, 0.92))
        pitch = np.degrees(bend - np.arctan2(-link[2], -link[1])) + trail * 0.08
        goal = R.from_euler("ZX", np.column_stack((roll + swing, pitch)), degrees=True)
        q[:, j] = (parent.inv() * goal).as_quat()
        pos = pos + goal.apply(link)
        parent = goal

    if name == "cast-moving":
        return q  # casting_stride supplies Braid.2 on the cape clock.
    trail, _, swing = R.from_quat(q[:, 25]).as_rotvec(degrees=True).T
    roll = 0.48 * side - x * 30 + swing
    pitch = settle(panels(q, wool) - pos[:, None], roll)
    pitch = np.maximum(pitch, np.radians(-23 - 13 * rider))
    # Let the tip fall back against the cloth as the turn brakes.
    if name == "spin":
        trail = np.minimum(trail * 1.5, trail)
    angles = np.column_stack((roll, np.degrees(pitch) + trail * 0.09))
    goal = R.from_euler("ZX", angles, degrees=True)
    q[:, 25] = (parent.inv() * goal).as_quat()
    return q
