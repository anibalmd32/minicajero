#![allow(clippy::expect_used)]

use minicajero_server::services::legacy_import::UploadedBackup;

#[test]
fn import_la_copia_del_respaldo_y_sus_archivos_de_sqlite_se_borran_siempre() {
    let path = UploadedBackup::new_path();
    let sidecars = ["", "-wal", "-shm", "-journal"].map(|suffix| {
        let mut file = path.clone().into_os_string();
        file.push(suffix);
        std::path::PathBuf::from(file)
    });
    for file in &sidecars {
        std::fs::write(file, b"x").expect("archivo");
    }
    drop(UploadedBackup::at(path));
    assert!(sidecars.iter().all(|file| !file.exists()));
}
