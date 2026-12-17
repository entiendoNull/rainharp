"""Bake the traveller's braid over the collar and to the left of Dawn."""

import numpy as np
from motion import JOINTS
from scipy.spatial.transform import Rotation as R


def spread(name, count):
    # The lower catch slides left as the rider mounts. Let the plait
    # settle down the middle again once the sword clears the shoulder.
    key = np.arange(count)
    if name.startswith("seat-"):
        return 27
    if name.startswith("mount-"):
        u = np.clip((key - 12) / 35, 0, 1)
        return 16 + 11 * u**2 * (3 - 2 * u)
    if name.startswith("unsling") or name == "cast-moving":
        if name == "cast-moving":
            key //= 39  # One full cast per interrupted draw pose.
        u = np.clip((key - 33) / 23, 0, 1)
        return 16 * (1 - u**2 * (3 - 2 * u))
    if name.startswith("dawn-") or name in (
        "brace",
        "flinch",
        "sweep",
        "backhand",
        "finish",
        "spin",
    ):
        return 0
    return 16


def drape(name, q):
    # Work in chest space so a nod can't drive the chain through the cloth.
    # Aim the first link just behind the high collar, allowing extra depth
    # when the head tilts back and lowers the tie.
    q = q.copy()
    head = R.from_quat(q[:, 2])
    root = np.subtract(JOINTS[23][2], JOINTS[2][2])
    x, y, z = (head.apply(root) + JOINTS[2][2]).T
    link = np.subtract(JOINTS[24][2], JOINTS[23][2])
    depth = 0.202 + z + np.maximum(0, 1.56 - y) * 0.55
    pitch = np.arcsin(np.clip(depth / np.linalg.norm(link), 0, 0.96))
    bend = np.degrees(pitch - np.arctan2(-link[2], -link[1]))

    # Casts have an independent stride clock, so allow for the highest
    # running fold. Keep the authored swing and trailing curl on each link.
    lift = np.maximum(0, R.from_quat(q[:, 19]).as_rotvec(degrees=True)[:, 0])
    if name == "cast-moving":
        lift[:] = 34  # 31 degrees of billow plus clearance for the gold trim.
    lift += 100 * abs(x)
    side = spread(name, len(q))
    links = (
        (side - x * 360, bend),
        (side - x * 80, -5 + 0.25 * lift + 120 * abs(x)),
        (0.55 * side - x * 30, -11 + 0.84 * lift),
    )
    parent = head
    for i, (roll, pitch) in enumerate(links, 23):
        trail, _, swing = R.from_quat(q[:, i]).as_rotvec(degrees=True).T
        angles = np.column_stack((roll + swing, pitch + trail * 0.25))
        goal = R.from_euler("ZX", angles, degrees=True)
        q[:, i] = (parent.inv() * goal).as_quat()
        parent = goal
    return q
