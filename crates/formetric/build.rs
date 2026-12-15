//! Génère l'icône multi-tailles puis embarque les ressources PE sous Windows.

use std::io::Write;
use std::path::{Path, PathBuf};

#[path = "src/logo.rs"]
mod logo;

const ICO_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/logo.rs");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");

    let manifest = PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR est défini par Cargo"),
    );
    let assets = manifest.join("..").join("..").join("assets");
    std::fs::create_dir_all(&assets).expect("impossible de créer le dossier assets");
    let icon = assets.join("formetric.ico");
    write_ico(&icon)
        .unwrap_or_else(|error| panic!("impossible de générer l'icône Formetric : {error}"));

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_windows_resources(&icon);
    }
}

fn write_ico(path: &Path) -> std::io::Result<()> {
    let mut directory = ico::IconDir::new(ico::ResourceType::Icon);
    for size in ICO_SIZES {
        let image = ico::IconImage::from_rgba_data(size, size, logo::rgba(size));
        let entry = ico::IconDirEntry::encode(&image)
            .map_err(|error| std::io::Error::other(error.to_string()))?;
        directory.add_entry(entry);
    }

    let mut bytes = Vec::new();
    directory.write(&mut bytes)?;
    if std::fs::read(path).is_ok_and(|current| current == bytes) {
        return Ok(());
    }

    let temporary = path.with_file_name("formetric.generated.ico");
    let mut file = std::fs::File::create(&temporary)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);

    if path.exists() {
        std::fs::remove_file(path)?;
    }
    std::fs::rename(temporary, path)
}

fn embed_windows_resources(icon: &Path) {
    let version =
        std::env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION est défini par Cargo");
    let mut version_parts: Vec<&str> = version
        .split('-')
        .next()
        .unwrap_or(&version)
        .split('.')
        .collect();
    while version_parts.len() < 4 {
        version_parts.push("0");
    }
    let windows_version = version_parts[..4].join(".");

    let mut resources = winresource::WindowsResource::new();
    resources
        .set_icon(
            icon.to_str()
                .expect("chemin d’icône UTF-8 requis par winresource"),
        )
        .set("ProductName", "Formetric")
        .set(
            "FileDescription",
            "Formetric — analyse et inspection de modèles 3D",
        )
        .set("CompanyName", "Aevuno")
        .set("LegalCopyright", "Copyright (c) 2026 Aevuno — Licence MIT")
        .set("OriginalFilename", "Formetric.exe")
        .set("InternalName", "formetric")
        .set("FileVersion", &windows_version)
        .set("ProductVersion", &windows_version);

    resources.compile().unwrap_or_else(|error| {
        panic!("échec d'intégration de l'icône et des métadonnées Windows : {error}")
    });
}
