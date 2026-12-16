use std::{env, path::PathBuf, process::Command};

fn main() {
    for name in ["terrace", "grove", "palace", "traveller", "mesh"] {
        println!("cargo:rerun-if-changed=art/{name}.py");
    }
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("terrace.mesh");
    let result = Command::new("python3")
        .args(["-B", "art/terrace.py"])
        .arg(path)
        .status()
        .expect("fix: install Python 3 to generate the terrace");
    assert!(
        result.success(),
        "fix: check the mesh generator output above"
    );
}
