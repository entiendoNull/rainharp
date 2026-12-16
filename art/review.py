"""Load the game mesh and Exact poses in Blender. Run via mac/review.sh."""

import math
import struct
import sys
from array import array
from pathlib import Path

import bpy
from mathutils import Quaternion, Vector

base = Path(__file__).resolve().parents[1]
output = base / "target"
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.name = "Rainharp | First water"
scene.render.resolution_x = 1920
scene.render.resolution_y = 1080
scene.render.resolution_percentage = 100
scene.render.fps = 30
scene.frame_start = 1
scene.world = bpy.data.worlds.new("Morning")
scene.world.color = (0.42, 0.59, 0.78)
groups = {}


def collection(name):
    if name not in groups:
        groups[name] = bpy.data.collections.new(name)
        scene.collection.children.link(groups[name])
    return groups[name]


def attach(name, data, folder):
    obj = bpy.data.objects.new(name, data)
    collection(folder).objects.link(obj)
    return obj


def camera(name, location, target):
    data = bpy.data.cameras.new(name)
    data.sensor_fit = "VERTICAL"
    data.sensor_height = 24.0
    data.lens = 12.0 / math.tan(0.48)
    data.clip_start = 0.07
    data.clip_end = 350
    cam = attach(name, data, "Cameras")
    cam.location = location
    cam.rotation_mode = "QUATERNION"
    cam.rotation_quaternion = (Vector(target) - Vector(location)).to_track_quat("-Z", "Y")
    cam["vertical_fov_radians"] = 0.96
    return cam


player = camera("01  The walk", (0, -4, 2), (0, 4, 2))
inspection = camera("02  Above the water", (12, -7, 7), (-1, 8, 2))
scene.camera = player


def light(name, kind, position, energy, tint):
    data = bpy.data.lights.new(name, kind)
    data.energy = energy
    data.color = tint
    ob = attach(name, data, "Light")
    ob.location = position
    return ob


sun = light("Low sun", "SUN", (6.8, 5.6, 8.2), 3.7, (1.0, 0.804, 0.554))
sun.rotation_euler = (-sun.location).to_track_quat("-Z", "Y").to_euler()
sun.data.angle = math.radians(3.1)
light("Kiln", "POINT", (-2.55, 3.35, 1.48), 310, (1.0, 0.29, 0.042)).data.shadow_soft_size = 0.26


def material(name):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    shader = mat.node_tree.nodes.get("Principled BSDF")
    vertex = mat.node_tree.nodes.new("ShaderNodeVertexColor")
    vertex.layer_name = "Pigment"
    vertex.location = (-460, 180)
    mat.node_tree.links.new(vertex.outputs["Color"], shader.inputs["Base Color"])
    shader.inputs["Roughness"].default_value = {"gold": 0.32, "water": 0.18, "cloth": 0.86}.get(
        name, 0.61
    )
    if name in ("gold", "trim"):
        shader.inputs["Metallic"].default_value = 0.57
    if name in ["window", "spark", "rill", "fire"]:
        mat.node_tree.links.new(vertex.outputs["Color"], shader.inputs["Emission Color"])
        shader.inputs["Emission Strength"].default_value = 1.5
    return mat


def make(name, kind, folder, vertices, faces, colours, normals=None):
    mesh = bpy.data.meshes.new(name + " • " + kind)
    mesh.from_pydata(vertices, [], faces)
    mesh.update()
    mesh.polygons.foreach_set("use_smooth", [True] * len(faces))
    if normals:
        mesh.normals_split_custom_set_from_vertices(normals)
    attr = mesh.color_attributes.new(name="Pigment", type="FLOAT_COLOR", domain="POINT")
    attr.data.foreach_set("color", colours)
    mesh.materials.append(material(kind))
    return attach(mesh.name, mesh, folder)


parts = []
with open(sys.argv[-1], "rb") as f:
    while header := f.read(48):
        name, kind, n, indices = struct.unpack("<24s16sII", header)
        name = name.rstrip(b"\0").decode()
        kind = kind.rstrip(b"\0").decode()
        packed = f.read(n * 28)
        tris = f.read(indices * 4)
        if name in ("Kiln sparks", "Seed"):
            continue
        coords = []
        normals = []
        rgba = array("f")
        for x, y, z, nx, ny, nz, r, g, b, a in struct.iter_unpack("<6f4B", packed):
            coords.append((x, -z, y))
            normals.append((nx, -nz, ny))
            rgba.extend((r / 255.0, g / 255.0, b / 255.0, a / 255.0))
        folder = "The traveller" if name.startswith("Elf.") else name
        obj = make(name, kind, folder, coords, list(struct.iter_unpack("<3I", tris)), rgba, normals)
        if folder == "The traveller":
            parts.append((obj, name))

# These are visual guides. Exact computes the final water and fire at scene depth.
sys.path.insert(0, str(base / "art"))
from mesh import grid, group, lathe, meshes

group("Shader guides")
for x, width in [(3, 2.14), (11, 1.72)]:
    rows = []
    for j in range(25):
        d = j / 24
        rows.append(
            [
                (
                    x + (i / 10 - 1) * width * (1 - 0.18 * d),
                    33.16 - 2.79 * d + 0.12 * math.sin(1.7 * i + d * 4),
                    10.88 - 11.86 * d,
                )
                for i in range(21)
            ]
        )
    grid(
        "foam",
        rows,
        (0.69, 0.87, 0.96),
        False,
        lambda j, i: 0.82 + 0.18 * math.cos(4 * i + j * 0.31),
    )
lathe(
    "fire",
    (-2.55, 3.35, 1.04),
    [(0, 0.38), (0.21, 0.41), (0.49, 0.22), (0.94, 0.014)],
    (1, 0.32, 0.021),
)
for (group_name, kind), (vertices, idx) in meshes.items():
    colours = array("f")
    for v, n, c in vertices:
        colours.extend((*c, 1.0))
    make(
        group_name,
        kind,
        group_name,
        [v for v, n, c in vertices],
        list(zip(*[iter(idx)] * 3)),
        colours,
    )

# Bake the exact game joint transforms into an editable rigid-part armature.
poses = {}
with (output / "walk.tsv").open() as f:
    for row in f:
        frame, part, *values = row.split()
        poses.setdefault(part, []).append((int(frame), [float(v) for v in values]))
rig = attach("Messenger", bpy.data.armatures.new("Rain cape"), "The traveller")
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")
for name in sorted(set(name for ob, name in parts)):
    bone = rig.data.edit_bones.new(name)
    bone.head = poses[name][0][1][:3]
    bone.tail = bone.head + Vector((0, 0.12, 0))
bpy.ops.object.mode_set(mode="OBJECT")
for ob, name in parts:
    ob.parent = rig
    ob.parent_type = "BONE"
    ob.parent_bone = name
    ob.location = (0, -rig.data.bones[name].length, 0)
for name, track in poses.items():
    target = player if name == "Elf.Camera" else rig.pose.bones[name]
    origin = Vector((0, 0, 0)) if target == player else rig.data.bones[name].head_local
    prev = None
    for frame, values in track:
        target.location = Vector(values[:3]) - origin
        q = Quaternion(values[3:])
        if target == player:
            q = q @ Quaternion((1, 0, 0), math.pi / 2)
        if prev is not None and prev.dot(q) < 0:
            q.negate()
        prev = q
        target.rotation_quaternion = q
        target.keyframe_insert("location", frame=frame, group=name)
        target.keyframe_insert("rotation_quaternion", frame=frame, group=name)
scene.frame_end = poses["Elf.Camera"][-1][0]
scene.frame_set(1)
bpy.context.view_layer.update()
for ob, name in parts:
    assert (ob.matrix_world.translation - Vector(poses[name][0][1][:3])).length < 0.001, name
for frame, label in [
    (1, "Under the root"),
    (78, "Cross the stream"),
    (127, "Basin"),
    (223, "Look back"),
    (342, "Home"),
]:
    scene.timeline_markers.new(label, frame=frame)
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type != "VIEW_3D":
            continue
        space = area.spaces.active
        space.camera = player
        space.region_3d.view_perspective = "CAMERA"
        space.region_3d.view_camera_zoom = 10
        space.region_3d.view_distance = 9
        space.region_3d.view_location = (0, 4, 1.2)
        space.overlay.show_overlays = False
        space.show_gizmo = False
        shade = space.shading
        shade.type = "SOLID"
        shade.light = "STUDIO"
        shade.color_type = "VERTEX"
        shade.show_cavity = True
        shade.cavity_type = "WORLD"
        shade.show_shadows = True
        shade.background_type = "WORLD"
scene["Review"] = (
    "Space plays the 15 second walk. The second camera looks down over the terrace. Use the Mac game for water, fire and final light."
)
bpy.context.view_layer.objects.active = player
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(output / "Rainharp.blend"))
