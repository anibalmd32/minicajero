#![allow(clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("carpeta") {
        let path = entry.expect("entrada").path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

fn sources() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    files
        .into_iter()
        .map(|path| {
            let relative = path
                .strip_prefix(&root)
                .expect("ruta")
                .to_string_lossy()
                .replace('\\', "/");
            (relative, fs::read_to_string(&path).expect("lectura"))
        })
        .collect()
}

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_uppercase()
}

#[test]
fn stock_solo_un_lugar_escribe_products_stock() {
    let writers: Vec<String> = sources()
        .into_iter()
        .filter(|(_, text)| normalized(text).contains("SET STOCK"))
        .map(|(path, _)| path)
        .collect();
    assert_eq!(writers, ["repositories/stock.rs"]);
}

#[test]
fn stock_solo_apply_delta_llama_al_repositorio_de_stock() {
    let callers: Vec<String> = sources()
        .into_iter()
        .filter(|(_, text)| text.contains("stock::add("))
        .map(|(path, _)| path)
        .collect();
    assert_eq!(callers, ["services/stock/mod.rs"]);
}

#[test]
fn stock_el_alta_de_productos_no_inserta_stock() {
    for (path, text) in sources() {
        let sql = normalized(&text);
        for insert in sql.split("INSERT INTO PRODUCTS").skip(1) {
            let columns = insert.split(')').next().unwrap_or_default();
            assert!(!columns.contains("STOCK"), "{path} inserta stock");
        }
    }
}
