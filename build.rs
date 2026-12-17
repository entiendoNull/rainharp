use exact_game_asset::Kind;
use exact_game_asset_bake::{bake, Inputs, Memo, Named, Seeds};
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    for name in [
        "vhar", "realm", "terrace", "skywalk", "grove", "palace", "mesh", "reach", "district",
        "spells",
    ] {
        println!("cargo:rerun-if-changed=art/{name}.py");
    }
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("terrace.mesh");
    let result = Command::new("python3")
        .args(["-B", "art/terrace.py"])
        .arg(&path)
        .status()
        .expect("fix: install Python 3 to generate the terrace");
    assert!(
        result.success(),
        "fix: check the mesh generator output above"
    );
    let output = path.parent().unwrap();
    let mut files = vec![];
    let mut named = vec![];
    for name in [
        "traveller.glb",
        "ashbound.glb",
        "fen0.glb",
        "fen1.glb",
        "fen2.glb",
        "rowan.glb",
        "folk0.glb",
        "folk1.glb",
        "folk2.glb",
        "folk3.glb",
        "folk4.glb",
        "folk5.glb",
        "folk6.glb",
        "folk7.glb",
    ] {
        let path = format!("assets/{name}");
        println!("cargo:rerun-if-changed={path}");
        files.push((
            name.into(),
            fs::read(&path).unwrap_or_else(|_| panic!("fix: restore {path}")),
        ));
        named.push(Named {
            path: name.into(),
            kind: Kind::Model,
            file: path.into(),
            line: 0,
        });
    }
    let inputs = Inputs {
        root: "assets".into(),
        files,
        declared: vec![],
        named,
        hz: 60,
    };
    let art = bake(&inputs, &Memo::default(), Seeds::default()).unwrap_or_else(|errors| {
        panic!(
            "{}",
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        );
    });
    // Pair exactly the same lengths the renderer baked. glTF time is f32,
    // so a mathematically integral boundary can legitimately round up.
    let mut clips = String::new();
    for clip in &art.clips {
        clips.push_str(&format!("({:?}, {}),", clip.name(), clip.length()));
    }
    fs::write(output.join("clips.rs"), format!("&[{clips}]"))
        .expect("write the baked clip lengths");
    fs::write(output.join("catalogue"), art.catalogue).expect("write the model catalogue");
    let mut records = String::new();
    let mut rows = 0;
    for (digest, bytes) in art.records {
        let model = exact_game_asset::animation::AnimatedModel::read(&bytes)
            .expect("fix: bake skinned actors with vertex colours");
        rows = rows.max(model.node_count() + model.joint_count());
        let file = format!("{digest:016x}.model");
        fs::write(output.join(&file), &*bytes).expect("write a baked model");
        records.push_str(&format!("({digest}, include_bytes!(\"{file}\")),\n"));
    }
    fs::write(output.join("rows.rs"), rows.to_string()).unwrap();
    fs::write(output.join("records.rs"), format!("&[\n{records}]")).expect("write model names");
}
