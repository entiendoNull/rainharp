"""Preserve Grab3D's mesh-space A pose, before Blender corrects the import bind."""

import hashlib
import sys
from pathlib import Path

import bpy

sys.path.insert(0, str(Path(__file__).parent))
from import_elf import reduce_skin

d = Path(sys.argv[-2]).read_bytes()
assert (
    hashlib.sha256(d).hexdigest()
    == "ec53a4b4c884bfdabe92696d76f3a2f096c96e82d6a076d98a2a32b24833503a"
), "fix: use Grab3D's rigged Dragonkin GLB"
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=sys.argv[-2], merge_vertices=False)
ob = next(o for o in bpy.context.scene.objects if o.type == "MESH")
bpy.context.view_layer.objects.active = ob
reduce_skin(ob, 32000, 158, 0)
