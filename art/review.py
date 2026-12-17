"""Load the game mesh and Exact poses in Blender. Run via mac/review.sh."""

import math
import re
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
track = Path(sys.argv[-2])
pasture = track.name.startswith("pasture-")
steel = track.name.startswith("steel-")
vhar = track.name.startswith("vhar-")
quest = vhar or pasture or steel or track.name.startswith("quest-")
hall = track.name.startswith("hall-")
scene.name = (
    "Rainharp | Vhar’Zaal"
    if vhar
    else "Rainharp | Harp Hall"
    if hall
    else "Rainharp | The east road"
    if quest
    else "Rainharp | The traveller"
)
scene.render.resolution_x = 1920
scene.render.resolution_y = 1080
scene.render.resolution_percentage = 100
scene.render.fps = 30
scene.frame_start = 1
scene.view_settings.exposure = 0.75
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
    cam.rotation_quaternion = (Vector(target) - Vector(location)).to_track_quat(
        "-Z", "Y"
    )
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
light(
    "Kiln", "POINT", (-2.55, 3.35, 1.48), 310, (1.0, 0.29, 0.042)
).data.shadow_soft_size = 0.26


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
    shader.inputs["Roughness"].default_value = {
        "gold": 0.32,
        "water": 0.18,
        "cloth": 0.86,
    }.get(name, 0.61)
    if name in ("gold", "trim"):
        shader.inputs["Metallic"].default_value = 0.57
    if name in ["window", "spark", "rill", "fire"]:
        mat.node_tree.links.new(
            vertex.outputs["Color"], shader.inputs["Emission Color"]
        )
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


channels = {}
ash_clips = {}
rowan_clips = {}
residents = {}
if quest or hall:
    if hall:
        camera("03  The falls", (3, 13, 9.6), (7, 37.5, 12.6))
        camera("04  The rain garden", (10.4, 44.6, 14.55), (7, 48.35, 13.25))
    else:
        landing = camera("03  Step down", (237.4, 5.2, 4.93), (239.8, 1.3, 5.0))
        landing.data.lens = 37
    for line in track.with_suffix(".ward.tsv").read_text().splitlines():
        tick, name, k, *values = line.split()
        if name == "rowan":
            rowan_clips[int(tick)] = values
            continue
        if name == "resident":
            residents.setdefault(k, {})[int(tick)] = values
            continue
        if name == "clips":
            ash_clips.setdefault(k, {})[int(tick)] = values
            continue
        channels.setdefault((name, k), {})[int(tick)] = list(map(float, values))
parts = {}
for name, k in channels:
    folder = "Effects"
    part = attach(name[1:].title() + " " + k, None, folder)
    part.empty_display_size = 0.07
    part.rotation_mode = "QUATERNION"
    parts[name, k] = part

# Instance the same trees as the game without baking every leaf into a separate mesh.
woodland = {}
if quest and not vhar:
    sys.path.insert(0, str(base / "art"))
    from realm import altitude

    for name, row in re.findall(
        r'\("(@\w+)",".*?",\[([^\]]+)\]\)',
        Path(sys.argv[-1]).with_name("trees.rs").read_text(),
    ):
        x, z, size, yaw = map(float, row.split(","))
        if x < 455:
            pose = ((x, -z, altitude(x, -z)), size, yaw)
            woodland.setdefault(name, []).append(pose)
            if name.startswith("@oak"):
                woodland.setdefault(f"@sprigs{name[-1]}", []).append(pose)
with open(sys.argv[-1], "rb") as f:
    while header := f.read(48):
        name, kind, n, indices = struct.unpack("<24s16sII", header)
        name = name.rstrip(b"\0").decode()
        kind = kind.rstrip(b"\0").decode()
        packed = f.read(n * 28)
        tris = f.read(indices * 4)
        if vhar and not name.startswith(("Vhar", "@")):
            field = re.fullmatch(r"Field ([0-9]+) [0-9]+", name)
            if not field or int(field[1]) < 256:
                continue
        if not vhar and name.startswith("Vhar"):
            continue
        if name in ("Kiln sparks", "Seed"):
            continue
        coords = []
        normals = []
        rgba = array("f")
        for x, y, z, nx, ny, nz, r, g, b, a in struct.iter_unpack("<6f4B", packed):
            coords.append((x, -z, y))
            normals.append((nx, -nz, ny))
            rgba.extend((r / 255.0, g / 255.0, b / 255.0, a / 255.0))
        faces = list(struct.iter_unpack("<3I", tris))
        if name in woodland:
            tree = make(name[1:], kind, "Wildwood", coords, faces, rgba, normals)
            for i, (location, size, yaw) in enumerate(woodland[name]):
                ob = tree if i == 0 else attach(name[1:], tree.data, "Wildwood")
                ob.location = location
                ob.scale = (size,) * 3
                ob.rotation_euler.z = yaw
        elif name.startswith("@"):
            for (base_name, k), part in parts.items():
                if name == base_name:
                    obj = make(
                        name[1:].title(),
                        kind,
                        part.users_collection[0].name,
                        coords,
                        faces,
                        rgba,
                        normals,
                    )
                    obj.parent = part
        else:
            make(name, kind, name, coords, faces, rgba, normals)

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

# Keep the game rig editable. The exporter writes tightly packed joint-local
# keys in Y-up metres, with identity rest rotations and one skin.
import json

import numpy as np


def blend(a, b, t):
    return a.slerp(b, t) if isinstance(a, Quaternion) else a.lerp(b, t)


def animate(target, key, value):
    if key == "rotation_quaternion" and target.rotation_quaternion.dot(value) < 0:
        value.negate()
    setattr(target, key, value)
    target.keyframe_insert(key, frame=frame)


def actor(file, label, folder):
    glb = (base / "assets" / file).read_bytes()
    end = 20 + struct.unpack_from("<I", glb, 12)[0]
    doc = json.loads(glb[20:end])

    def data(index):
        a = doc["accessors"][index]
        v = doc["bufferViews"][a["bufferView"]]
        return np.frombuffer(
            glb,
            dtype={5126: "<f4", 5123: "<u2", 5125: "<u4"}[a["componentType"]],
            offset=end + 8 + v["byteOffset"],
            count=a["count"]
            * {"VEC2": 2, "VEC3": 3, "VEC4": 4, "SCALAR": 1}[a["type"]],
        ).reshape(a["count"], -1)

    def z_up(p):
        return Vector((p[0], -p[2], p[1]))

    rig = attach(label, bpy.data.armatures.new(folder), folder)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    joints = doc["skins"][0]["joints"]
    bones = {}
    parents = {}
    for i in joints:
        n = doc["nodes"][i]
        b = rig.data.edit_bones.new(n["name"])
        bones[i] = b
        if i in parents:
            b.parent = bones[parents[i]]
        b.head = z_up(n["translation"]) + (
            b.parent.head if b.parent else Vector((0, 0, 0))
        )
        b.tail = b.head + Vector((0, 0.055, 0))
        for j in n.get("children", []):
            parents[j] = i
    bpy.ops.object.mode_set(mode="OBJECT")
    names = [doc["nodes"][i]["name"] for i in joints]
    for part in doc["meshes"][0]["primitives"]:
        kind = doc["materials"][part["material"]]["name"]
        attrs = {k: data(v) for k, v in part["attributes"].items()}
        p = attrs["POSITION"]
        colours = attrs.get("COLOR_0")
        if colours is None:
            pigment = doc["materials"][part["material"]]["pbrMetallicRoughness"][
                "baseColorFactor"
            ]
            colours = np.tile(pigment[:3], (len(p), 1))
        rgba = np.column_stack([colours, np.ones(len(p))]).astype("f").ravel()
        obj = make(
            label,
            kind,
            folder,
            [z_up(v) for v in p],
            data(part["indices"]).reshape(-1, 3).tolist(),
            rgba,
            [z_up(n) for n in attrs["NORMAL"]],
        )
        obj.parent = rig
        groups_for_joint = [obj.vertex_groups.new(name=n) for n in names]
        for i, (js, ws) in enumerate(zip(attrs["JOINTS_0"], attrs["WEIGHTS_0"])):
            for idx, weight in zip(js, ws):
                if weight > 0:
                    groups_for_joint[idx].add([i], float(weight), "REPLACE")
        obj.modifiers.new(name="Skin", type="ARMATURE").object = rig

    tracks = {}
    for anim in doc["animations"]:
        keys = {}
        for c in anim["channels"]:
            target = c["target"]
            keys[target["node"], target["path"]] = data(
                anim["samplers"][c["sampler"]]["output"]
            )
        tracks[anim["name"]] = keys

    def sample(clip, node, path, tick):
        values = tracks[clip].get((node, path))

        def cast(v):
            if path == "rotation":
                return Quaternion((v[3], v[0], -v[2], v[1]))
            if path == "scale":
                return Vector((v[0], v[2], v[1]))
            return z_up(v)

        if values is None:
            default = [0, 0, 0, 1] if path == "rotation" else [1, 1, 1]
            return cast(doc["nodes"][node].get(path, default))
        t = tick % (len(values) - 1)
        k = int(t)
        return blend(cast(values[k]), cast(values[k + 1]), t - k)

    properties = set().union(*(keys.keys() for keys in tracks.values()))

    def pose(first, t, second, u, mix):
        for i, name in zip(joints, names):
            b = rig.pose.bones[name]
            for prop in ["rotation", "translation", "scale"]:
                if (i, prop) not in properties:
                    continue
                a = sample(first, i, prop, t)
                b_value = sample(second, i, prop, u)
                if (i, prop) not in tracks[first] and mix > 0:
                    value = b_value
                elif (i, prop) not in tracks[second] and mix < 1:
                    value = a
                else:
                    value = blend(a, b_value, mix)
                if prop == "translation":
                    animate(b, "location", value - z_up(doc["nodes"][i]["translation"]))
                elif prop == "scale":
                    animate(b, "scale", value)
                else:
                    animate(b, "rotation_quaternion", value)

    return rig, pose


rig, traveller_pose = actor("traveller.glb", "Messenger", "The traveller")
if quest or hall:
    rig.parent = parts["@messenger", "0"]
else:
    rig.scale = (1.09,) * 3
if rowan_clips:
    horse, horse_pose = actor("rowan.glb", "Horse", "The horse")
    horse.parent = parts["@tack", "0"]
    for frame, (first, t, second, u, mix) in rowan_clips.items():
        horse_pose(first, float(t), second, float(u), float(mix))
for k, keys in residents.items():
    kind = next(iter(keys.values()))[0]
    citizen, stride = actor(f"folk{kind}.glb", "Resident " + k, "Silk market")
    citizen.parent = parts["@resident", k]
    for frame, (_, idle, clip, t, mix) in keys.items():
        stride(kind + "-rest", float(idle), kind + "-" + clip, float(t), float(mix))
for k, keys in ash_clips.items():
    model = next(iter(keys.values()))[0].split("-")[0]
    asset = model + ".glb" if model.startswith("fen") else "ashbound.glb"
    enemy, enemy_pose = actor(asset, "Hunter " + k, "Patrols")
    enemy.parent = parts["@ashbound", k]
    for frame, (first, t, second, u, mix) in keys.items():
        enemy_pose(first, float(t), second, float(u), float(mix))

rows = track.read_text().splitlines()
for key, part in parts.items():
    samples = channels[key]
    for frame, values in samples.items():
        animate(part, "location", values[:3])
        animate(part, "rotation_quaternion", Quaternion(values[3:7]))
        animate(part, "scale", values[7:])
    for frame in sorted(
        {edge for i in samples for edge in (i - 1, i + 1) if edge not in samples}
    ):
        animate(part, "scale", (0, 0, 0))
for row in rows:
    fields = row.split()
    frame = int(fields[0])
    x, y, z, qw, qx, qy, qz, ax, ay, az, heading, idle, phase = map(float, fields[1:14])
    first, second = fields[14:16]
    mix, portrait, *timing = map(float, fields[16:])
    angle, second_tick = timing or (
        0.96 - 0.31 * portrait**2 * (3 - 2 * portrait),
        phase,
    )
    animate(player, "location", (x, y, z))
    animate(
        player,
        "rotation_quaternion",
        Quaternion((qw, qx, qy, qz)) @ Quaternion((1, 0, 0), math.pi / 2),
    )
    animate(player.data, "lens", 12.0 / math.tan(0.5 * angle))
    if not (quest or hall):
        animate(rig, "location", (ax, ay, az))
        animate(rig, "rotation_euler", (0, 0, math.pi - heading))
    traveller_pose(
        first,
        idle if first in ("rest", "dawn-rest") else phase,
        second,
        second_tick,
        mix,
    )
scene.frame_end = len(rows)
if quest:
    # Follow the gloved hand in rig space, independent of the action lens.
    grip = camera("04  Dawn | grip", (0, 0, 0), (0, 0, -1))
    grip.data.lens = 44
    grip.data.clip_start = 0.008
    grip.parent = rig
    grip.parent_type = "BONE"
    grip.parent_bone = "Dawn"
    offset = Vector((-0.51, 0.082, -0.26))
    grip.location = offset - Vector((0, 0.055, 0))
    grip.rotation_quaternion = (-offset).to_track_quat("-Z", "Y")
    stance = camera("05  Into the saddle", (37.9, 2.48, 1.58), (40.0, -1.25, 1.32))
    stance.data.lens = 33
    neighbours = camera(
        "06  Market conversation", (36.99, 1.14, 1.43), (34.68, 3.92, 1.12)
    )
    neighbours.data.lens = 46
if pasture:
    side = camera("07  The saddle", (-3.15, 1.66, 1.82), (0, 0.12, 1.91))
    side.data.lens = 48
    whole = camera("08  The horse", (-4.2, 0.64, 1.45), (0, -0.17, 1.28))
    whole.data.lens = 33
    for shot in (side, whole):
        shot.parent = parts["@tack", "0"]
scene.frame_set(448 if vhar else 1236 if steel else 1304 if pasture else 944 if hall else 1106 if quest else 86)
bpy.context.view_layer.update()
traveller_marks = [
    (1, "Approach"),
    (45, "Portrait"),
    (86, "Cape at rest"),
    (108, "First steps"),
    (182, "Hem settling"),
    (187, "Turn"),
    (239, "Jog"),
    (278, "Sprint"),
    (317, "The falls"),
    (442, "The braid"),
]
quest_marks = [
    (1, "Aelthirion"),
    (354, "Walk to the near side"),
    (375, "Take the saddle"),
    (390, "Boot in the iron"),
    (398, "Weight on the stirrup"),
    (406, "Clear the cantle"),
    (420, "Seated"),
    (448, "Take the reins"),
    (575, "Copperwood"),
    (881, "Plains of Havoc"),
    (1006, "Step down"),
    (1040, "Weight returns to the ground"),
    (1054, "The patrol"),
    (1061, "Aim Upwell"),
    (1063, "The loaded shoulder"),
    (1067, "Talons at contact"),
    (1074, "Cancel"),
    (1096, "Sunburst"),
    (1108, "Load the lead foot"),
    (1112, "Veil stops the charge"),
    (1113, "Veil at full extension"),
    (1117, "Bring the rear boot through"),
    (1123, "Veil catches the claw"),
    (1156, "Upwell"),
    (1185, "Cut across the opening"),
    (1201, "Take the second grip"),
    (1216, "High hold"),
    (1226, "Release the overhead"),
    (1230, "Overhead contact"),
    (1233, "Follow through"),
    (1243, "Return to stance"),
    (1271, "Renewal"),
]
if steel:
    quest_marks = quest_marks[:13] + [
        (1063, "The loaded shoulder"),
        (1067, "Talons at contact"),
        (1089, "Forehand"),
        (1106, "Return cut"),
        (1141, "First foe falls"),
        (1181, "Sidestep"),
        (1185, "Claw passes by"),
        (1193, "Step back into reach"),
        (1204, "Plant"),
        (1210, "Wind up"),
        (1217, "Pivot"),
        (1226, "Release the turn"),
        (1231, "Spin contact"),
        (1236, "Balance over the front boot"),
        (1241, "Recover over the front boot"),
        (1251, "Return to stance"),
    ]
hall_marks = [
    (1, "The terrace"),
    (83, "West landing"),
    (178, "Flight of leaves"),
    (269, "West aqueduct"),
    (391, "Harp Hall"),
    (446, "Garden entrance"),
    (471, "The first petals"),
    (501, "The spring opens"),
    (643, "Through the crown"),
    (735, "Above the falls"),
    (873, "East aqueduct"),
    (978, "East bank"),
    (1009, "Below the tower"),
    (1140, "Root Walk"),
    (1280, "Silk Market"),
]
if pasture:
    quest_marks = quest_marks[:10] + [
        (1210, "Check the reins"),
        (1304, "The mantle at rest"),
        (1340, "Lower the head"),
        (1408, "Graze"),
        (1421, "Riding input"),
        (1464, "Gallop"),
        (1530, "Step down"),
        (1640, "A few steps"),
        (1810, "Return to grass"),
    ]
if vhar:
    quest_marks = [
        (1, "The cleft"), (169, "The split crown"), (300, "The ford patrol"),
        (369, "The stair guard"), (448, "Coil"), (465, "Sunburst"),
        (481, "Veil"), (513, "Upwell"), (528, "Last guard"), (730, "Summit overlook"),
    ]
for frame, label in hall_marks if hall else quest_marks if quest else traveller_marks:
    mark = scene.timeline_markers.new(label, frame=frame)
    if quest and not vhar and frame in (1, 354, 448, 1006, 1054):
        mark.camera = {354: stance, 1006: landing}.get(frame, player)

    if pasture and frame in (1210, 1340, 1464, 1530):
        mark.camera = side if frame in (1210, 1464) else whole

if quest:
    scene.camera = side if pasture else player

for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type != "VIEW_3D":
            continue
        space = area.spaces.active
        space.camera = scene.camera
        space.region_3d.view_perspective = "CAMERA"
        space.region_3d.view_camera_zoom = 10
        space.region_3d.view_distance = 1.65
        space.region_3d.view_location = (0, 0, 1.58)
        space.overlay.show_overlays = False
        space.show_gizmo = False
        shade = space.shading
        shade.type = "SOLID"
        shade.light = "STUDIO"
        shade.color_type = "VERTEX"
        shade.show_cavity = True
        shade.cavity_type = "WORLD"
        shade.show_shadows = True
        shade.shadow_intensity = 0.25
        shade.background_type = "WORLD"
scene["Review"] = (
    "Space plays the walk, jog and sprint. Frame 45 shows the face, 86 the cape at rest, 442 the braid. The second camera looks down over the terrace. Use the Mac game for water, fire and final light."
)
if hall:
    scene["Review"] = (
        "Scrub from the terrace at 1 to the upper crossing at 391. The flower opens at 471. Look back at 735 and check the east bank at 978 and the tower at 1009. Cameras 03 and 04 frame the falls and pool."
    )
if quest:
    scene["Review"] = (
        "Play the shield step from 1106. Scrub to 1067 for the sweep and 1112 for the block. The finishing blow lands at 1230. The game renders the wind, spell light, shield and score."
    )
if steel:
    scene["Review"] = (
        "Play from 1181 for the sidestep or 1203 for the turn. Watch the grip at 1231, the high free hand and bent knee at 1236 and the cape settling at 1251. The game adds the air, dust and smoke."
    )
bpy.context.view_layer.objects.active = player
if vhar:
    scene["Review"] = "Scrub the charge at 369, the guards’ blades at 448 and the stagger at 513. Use Exact for the water, mist and spells."
if quest and not vhar:
    # Share the animated objects while keeping the ride's camera cuts out of the close-up.
    market = bpy.data.scenes.new("Rainharp | Silk Market")
    for child in scene.collection.children:
        market.collection.children.link(child)
    market.world = scene.world
    market.view_settings.exposure = scene.view_settings.exposure
    market.render.fps = scene.render.fps
    market.camera = neighbours
    market.frame_start, market.frame_end = 330, 594
    market.frame_set(381)
    market["Review"] = (
        "Play the conversation with Space. Switch scenes to The east road for the horse and the mountain road."
    )
    bpy.context.view_layer.objects.active = side if pasture else player
    if pasture:
        scene["Review"] = (
            "Space plays from the saddle. Frame 1408 shows grazing, 1421 the first step, 1464 the gallop and 1530 the dismount. Check the loose horse from 1640."
        )

bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(
    filepath=str(
        output
        / (
            "Rainharp-Vhar-Zaal.blend"
            if vhar
            else "Rainharp-Hall.blend"
            if hall
            else "Rainharp-Pasture.blend"
            if pasture
            else "Rainharp-Spin.blend"
            if steel
            else "Rainharp-Ashbound.blend"
            if quest
            else "Rainharp-Hero.blend"
        )
    )
)
