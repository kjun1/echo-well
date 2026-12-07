//! Embed the same catalog fragments that the live content loader discovers.
#[path = "src/content/files.rs"]
mod files;

use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for domain in ["rules", "encounters", "en", "presentation"] {
        let directory = root.join("content").join(domain);
        println!("cargo:rerun-if-changed={}", directory.display());
        let mut source = String::from("&[\n");
        for path in files::paths(&directory).expect("read catalog directory") {
            let name = path.file_name().unwrap().to_str().unwrap();
            source.push_str(&format!("({name:?}, include_str!({path:?})),\n"));
        }
        source.push(']');
        fs::write(out.join(format!("{domain}.rs")), source).unwrap();
    }
    println!("cargo:rerun-if-changed=src/content/files.rs");
    println!("cargo:rerun-if-changed=build.rs");
}
