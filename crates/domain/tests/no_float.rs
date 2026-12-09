#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;

fn rust_files(dir: &Path, files: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(fs::read_to_string(&path).unwrap());
        }
    }
}

#[test]
fn ningun_archivo_del_crate_usa_coma_flotante() {
    let mut files = Vec::new();
    rust_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    assert!(!files.is_empty());
    for source in files {
        let has_float = source
            .split(|letter: char| !letter.is_alphanumeric() && letter != '_')
            .any(|word| word == "f32" || word == "f64");
        assert!(!has_float, "el crate de dominio no debe usar f32 ni f64");
    }
}
