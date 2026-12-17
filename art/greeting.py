"""One quiet pass along Rowan's neck, mirrored on the two flanks."""

import numpy as np
from scipy.spatial.transform import Rotation as R

from dawn import GRIP, arm, chest_pose, mix, palm, stowed
from motion import angles, body_clips, smooth


def strokes():
    _, rest, body = next(body_clips())
    for name, side, j in [("stroke-left", 1, 12), ("stroke-right", -1, 6)]:
        roots, frames = rest[:157].copy(), body[:157].copy()
        contacts = []
        for t, (root, frame) in enumerate(zip(roots, frames)):
            reach = smooth((t - 6) / 42) * smooth((151 - t) / 44)
            lean = smooth(t / 40) * smooth((156 - t) / 45)
            slide = smooth((t - 53) / 55)
            tilt = 12 + 4 * slide
            frame[1] = mix(
                R.from_quat(frame[1]), angles(-side * 14, tilt, -side * 2), lean
            ).as_quat()
            centre, chest = chest_pose(root, frame)
            look = angles(side * (21 - 13 * slide), 5 + 13 * slide, -side * 4)
            frame[2] = mix(R.from_quat(frame[2]), chest.inv() * look, lean).as_quat()
            # Keep the yoke with the shoulders. Let the hem settle behind
            # the belt as the chest comes forward to meet the horse.
            for k in (15, 19):
                turn = angles(side * 4 * lean, (15 - tilt) * lean)
                frame[k] = (turn * R.from_quat(frame[k])).as_quat()
                frame[k + 2] = (angles(0, -6 * lean) * R.from_quat(frame[k + 2])).as_quat()
            frame[23] = (angles(-side * 8 * lean, -9 * lean) * R.from_quat(frame[23])).as_quat()
            if reach == 0:
                continue
            # The heel of the palm crosses from the mane to the widening
            # base of the neck. Distances include the actor's 1.09 scale.
            contact = np.array([
                side * (0.139 - 0.202 * slide),
                1.636 - 0.193 * slide,
                0.525 - 0.047 * slide,
            ]) / 1.09
            fingers = np.array([-side * (0.29 + 0.28 * slide), 0.89 - 0.21 * slide, 0.12])
            fingers /= np.linalg.norm(fingers)
            thumb = np.cross([0, 0, -side], -fingers)
            thumb /= np.linalg.norm(thumb)
            hand = R.from_matrix(np.column_stack((np.cross(-fingers, thumb), -fingers, thumb)))
            shoulder = centre + chest.apply([side * 0.195, 0.293, 0])
            goal = contact - hand.apply(GRIP) - shoulder
            pose = arm(j, chest, goal, hand, np.array([side * 0.48, -1.0, -0.17]))
            for k, joint in enumerate(pose, j):
                frame[k] = mix(R.from_quat(frame[k]), joint, reach).as_quat()
            if reach == 1:
                contacts.append((t, contact))
        points, _ = palm(roots, frames, j)
        for t, target in contacts:
            assert np.linalg.norm(points[t] - target) < 0.001
        yield name, roots, frames, stowed(roots, frames, name)
