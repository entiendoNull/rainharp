"""Fit Rowan’s bridle and rig the tips of the ears under the existing poll."""

import json
import struct

import numpy as np
from bridle import bridle
from scipy.spatial.transform import Rotation


def alert(source, output):
    data = source.read_bytes()
    size = struct.unpack_from("<I", data, 12)[0]
    doc = json.loads(data[20 : size + 20])
    blob = bytearray(data[size + 28 :])
    skin = doc["skins"][0]
    nodes = doc["nodes"]

    def read(index, columns, dtype="<f4"):
        a = doc["accessors"][index]
        view = doc["bufferViews"][a["bufferView"]]
        return np.frombuffer(
            blob, dtype, a["count"] * columns, view["byteOffset"]
        ).reshape(-1, columns)

    def store(values, kind, component=5126):
        block = values.astype(
            {5126: "<f4", 5123: "<u2", 5125: "<u4"}[component]
        ).tobytes()
        doc["accessors"].append(
            {
                "bufferView": len(doc["bufferViews"]),
                "componentType": component,
                "count": len(values),
                "type": kind,
            }
        )
        doc["bufferViews"].append(
            {"buffer": 0, "byteOffset": len(blob), "byteLength": len(block)}
        )
        blob.extend(block)
        return len(doc["accessors"]) - 1

    binds = read(skin["inverseBindMatrices"], 16).copy()
    poll = next(i for i, n in enumerate(nodes) if n["name"] == "Poll")
    root = -binds[skin["joints"].index(poll), 12:15]
    for side in (-1, 1):
        pivot = np.array([side * 0.081, 1.922, 1.159])
        node = len(nodes)
        nodes.append(
            {
                "name": "Ear.R" if side < 0 else "Ear.L",
                "translation": (pivot - root).tolist(),
            }
        )
        nodes[poll].setdefault("children", []).append(node)
        index = len(skin["joints"])
        skin["joints"].append(node)
        bind = np.eye(4).ravel()
        bind[12:15] = -pivot
        binds = np.vstack((binds, bind))

        for primitive in doc["meshes"][0]["primitives"]:
            attrs = primitive["attributes"]
            x, y, z = read(attrs["POSITION"], 3).copy().T
            use = (side * x > 0.036) & (y > 1.916) & (z > 1.12)
            weight = np.clip((y[use] - 1.916) / 0.031, 0.0, 1.0)
            read(attrs["JOINTS_0"], 4, "<u2")[use] = [
                index,
                skin["joints"].index(poll),
                0,
                0,
            ]
            read(attrs["WEIGHTS_0"], 4)[use] = np.column_stack(
                (weight, 1 - weight, np.zeros((len(weight), 2)))
            )

        for clip in doc["animations"]:
            t = clip["samplers"][0]["input"]
            time = read(t, 1).ravel().copy()
            flick = np.zeros_like(time)
            if clip["name"] in ("courser-graze", "courser-rest"):
                for beat, width, gain in (
                    (0.8, 0.19, 0.56),
                    (2.93, 0.31, 1),
                    (3.36, 0.16, 0.68),
                    (6.48, 0.26, 0.92),
                    (8.64, 0.35, 0.76),
                    (11.17, 0.22, 1),
                ):
                    beat += side * (0.18 if width > 0.23 else 0.39)
                    if beat + width < time[-1]:
                        flick += (
                            gain * np.maximum(0, 1 - ((time - beat) / width) ** 2) ** 2
                        )
            q = Rotation.from_euler(
                "xyz",
                np.stack((-31 * flick, side * 27 * flick, -side * 18 * flick), axis=1),
                degrees=True,
            )
            clip["channels"].append(
                {
                    "sampler": len(clip["samplers"]),
                    "target": {"node": node, "path": "rotation"},
                }
            )
            clip["samplers"].append(
                {
                    "input": t,
                    "output": store(q.as_quat(), "VEC4"),
                    "interpolation": "LINEAR",
                }
            )
    positions, normals, colours, indices = bridle()
    position = store(positions, "VEC3")
    for key, bound in (("min", np.min), ("max", np.max)):
        doc["accessors"][position][key] = bound(
            positions.astype("<f4"), axis=0
        ).tolist()
    count = len(positions)
    doc["meshes"][0]["primitives"].append(
        {
            "material": 0,
            "indices": store(indices, "SCALAR", 5125),
            "attributes": {
                "POSITION": position,
                "NORMAL": store(normals, "VEC3"),
                "COLOR_0": store(colours, "VEC3"),
                "TEXCOORD_0": store(np.zeros((count, 2)), "VEC2"),
                "JOINTS_0": store(
                    np.tile([skin["joints"].index(poll), 0, 0, 0], (count, 1)),
                    "VEC4",
                    5123,
                ),
                "WEIGHTS_0": store(np.tile([1, 0, 0, 0], (count, 1)), "VEC4"),
            },
        }
    )
    skin["inverseBindMatrices"] = store(binds, "MAT4")
    doc["buffers"][0]["byteLength"] = len(blob)
    header = json.dumps(doc, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    output.write_bytes(
        struct.pack(
            "<4sIII4s", b"glTF", 2, 28 + len(header) + len(blob), len(header), b"JSON"
        )
        + header
        + struct.pack("<I4s", len(blob), b"BIN\0")
        + blob
    )
