"""Write the game and Blender review from the same weighted glTF skin."""

import json
import struct
from pathlib import Path

import braid
import hem
import numpy as np
from dawn import GRIP, takes
from glove import HINGES, finger_keys
from motion import JOINTS


def write(parts, path, clips=None, rig=None):
    joints = JOINTS if rig is None else rig
    blob = bytearray()
    nodes = []
    positions = np.array([p for name, parent, p in joints])
    for i, (name, parent, p) in enumerate(joints):
        offset = p if parent is None else (positions[i] - positions[parent]).tolist()
        nodes.append({"name": name, "translation": offset, "rotation": [0.0, 0.0, 0.0, 1.0]})
        if parent is not None:
            nodes[parent].setdefault("children", []).append(i)
    sword = len(nodes)
    if rig is None:
        nodes[8]["children"] = [sword]
        nodes.append({"name": "Dawn", "translation": GRIP, "rotation": [0, 0, 0, 1]})
    fingers = HINGES if "Dawn" in parts else []
    bind = list(positions)
    if rig is None:
        bind.append(positions[8] + GRIP)
    for name, parent, p, _ in fingers:
        nodes[parent].setdefault("children", []).append(len(nodes))
        nodes.append({"name": name, "translation": (p - bind[parent]).tolist()})
        bind.append(p)
    if fingers:
        for name, parent, pivot in hem.FOLDS:
            nodes[parent].setdefault("children", []).append(len(nodes))
            nodes.append({"name": name, "translation": (pivot - bind[parent]).tolist()})
            bind.append(pivot)
    mesh_index = len(nodes)
    nodes.append({"name": "The traveller" if rig is None else "Lizardman", "mesh": 0, "skin": 0})
    doc = {
        "asset": {"version": "2.0", "generator": "Rainharp"},
        "scene": 0,
        "scenes": [{"nodes": [0, mesh_index]}],
        "nodes": nodes,
        "bufferViews": [],
        "accessors": [],
        "animations": [],
        "materials": [],
        "meshes": [{"primitives": []}],
    }

    def data(a, kind, component=5126):
        a = np.asarray(a, dtype={5126: "<f4", 5123: "<u2", 5125: "<u4"}[component])
        assert np.isfinite(a).all()
        doc["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": a.nbytes})
        blob.extend(a.tobytes())
        blob.extend(bytes(-len(blob) % 4))
        attr = {
            "bufferView": len(doc["bufferViews"]) - 1,
            "componentType": component,
            "count": len(a),
            "type": kind,
        }
        if kind == "SCALAR":
            attr.update(min=[float(a.min())], max=[float(a.max())])
        doc["accessors"].append(attr)
        return len(doc["accessors"]) - 1

    inv = np.tile(np.eye(4), (mesh_index, 1, 1))
    inv[:, 3, :3] = -np.asarray(bind)
    doc["skins"] = [
        {
            "name": "Messenger",
            "joints": list(range(mesh_index)),
            "skeleton": 0,
            "inverseBindMatrices": data(inv, "MAT4"),
        }
    ]
    for mat, (pos, norm, col, w, tri) in parts.items():
        if fingers and mat in ("Wool", "Gold"):
            w = hem.bind(pos, w)
        joint = np.argsort(-w, axis=1)[:, :4]
        weight = np.take_along_axis(w, joint, axis=1)
        assert weight.min() >= 0 and weight.sum(1).min() > 0.01
        weight /= weight.sum(1, keepdims=True)
        a = data(pos, "VEC3")
        doc["accessors"][a].update(min=pos.min(0).tolist(), max=pos.max(0).tolist())
        attrs = {
            "POSITION": a,
            "NORMAL": data(norm, "VEC3"),
            "COLOR_0": data(col.clip(0, 1), "VEC3"),
            "JOINTS_0": data(joint, "VEC4", 5123),
            "WEIGHTS_0": data(weight, "VEC4"),
        }
        material = len(doc["materials"])
        metallic, rough = {
            "Dawn": (0.52, 0.27),
            "Gold": (0.57, 0.38),
            "Hair": (0.12, 0.48),
            "Wool": (0.02, 0.85),
        }.get(mat, (0, 0.73))
        doc["materials"].append(
            {
                "name": mat,
                "doubleSided": True,
                "pbrMetallicRoughness": {
                    "metallicFactor": metallic,
                    "roughnessFactor": rough,
                },
            }
        )
        doc["meshes"][0]["primitives"].append(
            {
                "material": material,
                "indices": data(tri.ravel(), "SCALAR", 5125),
                "attributes": attrs,
            }
        )

    def animation(name, count):
        time = data(np.arange(count) / 60, "SCALAR")
        clip = {"name": name, "channels": [], "samplers": []}
        doc["animations"].append(clip)

        def keys(node, prop, values, kind):
            clip["channels"].append(
                {
                    "sampler": len(clip["samplers"]),
                    "target": {"node": node, "path": prop},
                }
            )
            clip["samplers"].append(
                {"input": time, "output": data(values, kind), "interpolation": "LINEAR"}
            )

        return keys

    for name, roots, rotations, blade in takes() if clips is None else clips:
        keys = animation(name, len(roots))
        upper = name.startswith(("unsling-", "cast-"))
        lower = name.startswith(("legs-", "stride-"))
        casting = name.startswith(("cast-", "stride-"))
        if fingers and name.startswith("stride-"):
            rotations = braid.casting_stride(rotations, parts["Wool"])
        elif fingers and not lower:
            rotations = braid.drape(name, rotations, parts["Wool"])
        if not upper:
            keys(0, "translation", roots, "VEC3")
        if name in ("rest", "dawn-rest"):
            # A quick closure, brief pause and slower release as he turns.
            blink = np.interp(np.arange(len(roots)), [0, 69, 72, 73, 80, 240], [0, 0, 1, 1, 0, 0])
            for i, vertical in [(-2, -0.007), (-1, 0.003)]:
                node = sword + i
                rest = positions[node] - positions[2]
                keys(
                    node,
                    "translation",
                    rest + blink[:, None] * [0, vertical, 0.0007],
                    "VEC3",
                )
        for node, values in enumerate(rotations.transpose(1, 0, 2)):
            # The free end rests on the cape even when its clock differs from the head.
            stride = node in (0, 3, 4, 5, 9, 10, 11) or (casting and (15 <= node < 23 or node == 25))
            if (upper and stride) or (lower and not stride):
                continue
            keys(node, "rotation", values, "VEC4")
        if blade is not None:
            keys(sword, "translation", blade[0], "VEC3")
            keys(sword, "rotation", blade[1], "VEC4")
        if fingers:
            for node, values in finger_keys(name, len(roots)):
                keys(node, "rotation", values, "VEC4")
        if fingers and name.startswith("seat-"):
            for node, values in enumerate(hem.wind(name), hem.START):
                keys(node, "rotation", values, "VEC4")
    if fingers:
        keys = animation("hem-wind", hem.PERIOD + 1)
        for node, values in enumerate(hem.wind(), hem.START):
            keys(node, "rotation", values, "VEC4")
    doc["buffers"] = [{"byteLength": len(blob)}]
    j = json.dumps(doc, separators=(",", ":")).encode()
    j += b" " * (-len(j) % 4)
    header = struct.pack("<4sIIII", b"glTF", 2, len(j) + len(blob) + 28, len(j), 0x4E4F534A)
    Path(path).write_bytes(header + j + struct.pack("<II", len(blob), 0x004E4942) + blob)
