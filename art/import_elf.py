"""Blender import for the approved Grab3D elf. Only used when rebuilding the actor."""

import hashlib
import sys
from pathlib import Path

import bpy
import numpy as np


def unpack(source, budget):
    if (
        hashlib.sha256(source.read_bytes()).hexdigest()
        != "4e4a39579a2d7d799fd428d16afea5d1018d9f35d65f7d8da264cf2d9414f327"
    ):
        raise ValueError("fix: supply the approved elf-rigged.glb")
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(source))
    for ob in bpy.context.scene.objects:
        if ob.type == "ARMATURE":
            ob.animation_data_clear()
            ob.data.pose_position = "REST"
    ob = next(o for o in bpy.context.scene.objects if o.type == "MESH")
    reduce_skin(ob, budget, 146)


def reduce_skin(ob, budget, face, factor=100.0):
    bpy.context.view_layer.objects.active = ob
    dec = ob.modifiers.new("Preserve silhouette", "DECIMATE")
    dec.ratio = budget / len(ob.data.polygons)

    # Keep the original geometry around the eyes, ears and braid.
    mask = ob.vertex_groups.new(name="body reduction")
    mask.add([v.index for v in ob.data.vertices if v.co.z < face], 1.0, "REPLACE")
    dec.vertex_group = mask.name
    dec.vertex_group_factor = factor
    dec.use_collapse_triangulate = True
    bpy.ops.object.modifier_apply(modifier=dec.name)

    ob.vertex_groups.remove(ob.vertex_groups["body reduction"])
    mesh = ob.data
    mesh.calc_loop_triangles()
    # Split the vertices along island seams and retain their original rig influences.
    loops = np.empty(len(mesh.loop_triangles) * 3, dtype=np.int32)
    mesh.loop_triangles.foreach_get("loops", loops)
    vi = np.empty(len(mesh.loops), dtype=np.int32)
    mesh.loops.foreach_get("vertex_index", vi)
    uv = np.empty(len(mesh.loops) * 2, dtype=np.float32)
    mesh.uv_layers.active.data.foreach_get("uv", uv)
    uv = uv.reshape(-1, 2)
    uv[:, 1] = 1 - uv[:, 1]
    uv[:, 0] = np.clip(uv[:, 0], 0.0, 1.0)
    unique, indices = np.unique(
        np.column_stack([vi[loops], uv[loops]]), axis=0, return_inverse=True
    )
    vertex = unique[:, 0].astype(int)
    points = np.array([v.co[:] for v in mesh.vertices])
    normals = np.array([v.normal[:] for v in mesh.vertices])

    def yup(a):
        return a[vertex][:, [0, 2, 1]] * [1, 1, -1]

    names = [g.name for g in ob.vertex_groups]
    weights = np.zeros((len(mesh.vertices), len(names)))
    for v in mesh.vertices:
        for g in v.groups:
            weights[v.index, g.group] = g.weight
    np.savez(
        sys.argv[-1],
        positions=yup(points),
        normals=yup(normals),
        uv=unique[:, 1:],
        index=indices.ravel(),
        weights=weights[vertex],
        names=names,
    )


if __name__ == "__main__":
    unpack(Path(sys.argv[-2]), 105000)
