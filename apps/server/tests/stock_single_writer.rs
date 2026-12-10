#![allow(clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

fn files_with(directory: &Path, extension: &str, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("carpeta") {
        let path = entry.expect("entrada").path();
        if path.is_dir() {
            files_with(&path, extension, found);
        } else if path.extension().is_some_and(|found| found == extension) {
            found.push(path);
        }
    }
}

fn read_all(folder: &str, extension: &str) -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
    let mut files = Vec::new();
    files_with(&root, extension, &mut files);
    files
        .into_iter()
        .map(|path| {
            let relative = path
                .strip_prefix(&root)
                .expect("ruta")
                .to_string_lossy()
                .replace('\\', "/");
            (
                format!("{folder}/{relative}"),
                fs::read_to_string(&path).expect("lectura"),
            )
        })
        .collect()
}

fn sources() -> Vec<(String, String)> {
    read_all("src", "rs")
}

fn everything() -> Vec<(String, String)> {
    let mut all = sources();
    all.extend(read_all("migrations", "sql"));
    all
}

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_uppercase()
}

fn is_identifier(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || letter == '_' || letter == '.'
}

fn assigns_stock(set_clause: &str) -> bool {
    set_clause.match_indices("STOCK").any(|(index, _)| {
        let before = set_clause[..index].chars().next_back();
        let after = set_clause[index + "STOCK".len()..].trim_start();
        !before.is_some_and(is_identifier) && after.starts_with('=') && !after.starts_with("==")
    })
}

fn writes_products_stock(text: &str) -> bool {
    let sql = normalized(text);
    sql.split("UPDATE PRODUCTS").skip(1).any(|statement| {
        let clause = statement.split(" WHERE ").next().unwrap_or_default();
        let clause = clause.split(';').next().unwrap_or_default();
        assigns_stock(clause)
    })
}

#[test]
fn stock_detecta_cualquier_asignacion_a_stock_en_products() {
    assert!(writes_products_stock("UPDATE products SET stock = 1 WHERE id = 1"));
    assert!(writes_products_stock(
        "update products\n set name = 'x', stock=stock - 1 where id = 1"
    ));
    assert!(writes_products_stock("UPDATE products p SET active = true, STOCK = 3"));
    assert!(!writes_products_stock(
        "UPDATE products SET low_stock = 1, stock_after = 2 WHERE stock = 1"
    ));
    assert!(!writes_products_stock("UPDATE invoices SET stock = 1"));
}

#[test]
fn stock_solo_un_lugar_escribe_products_stock() {
    let writers: Vec<String> = everything()
        .into_iter()
        .filter(|(_, text)| writes_products_stock(text))
        .map(|(path, _)| path)
        .collect();
    assert_eq!(writers, ["src/repositories/stock.rs"]);
}

#[test]
fn stock_solo_apply_delta_llama_al_repositorio_de_stock() {
    let callers: Vec<String> = sources()
        .into_iter()
        .filter(|(_, text)| text.contains("stock::add("))
        .map(|(path, _)| path)
        .collect();
    assert_eq!(callers, ["src/services/stock/mod.rs"]);
}

#[test]
fn stock_el_alta_de_productos_no_inserta_stock() {
    for (path, text) in everything() {
        let sql = normalized(&text);
        for insert in sql.split("INSERT INTO PRODUCTS").skip(1) {
            let columns = insert.split(')').next().unwrap_or_default();
            assert!(!columns.contains("STOCK"), "{path} inserta stock");
        }
    }
}

#[test]
fn stock_solo_la_importacion_fija_el_stock_importado() {
    let callers: Vec<String> = sources()
        .into_iter()
        .filter(|(_, text)| text.contains("stock::set_imported("))
        .map(|(path, _)| path)
        .collect();
    assert_eq!(callers, ["src/services/legacy_import/writer.rs"]);
}
