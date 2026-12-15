//! Commandes de livraison Formetric :
//! `check-tag <tag>`, `portable`, et `sums`.

use std::io::{Seek, Write};
use std::path::{Path, PathBuf};

use semver::Version;
use sha2::{Digest, Sha256};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask doit être directement sous la racine du workspace")
        .to_path_buf()
}

fn parse_tag(tag: &str) -> Option<(Version, &'static str)> {
    let version = Version::parse(tag.strip_prefix('v')?).ok()?;
    if !version.build.is_empty() {
        return None;
    }

    let prerelease = version.pre.as_str();
    let channel = if prerelease.is_empty() {
        "stable"
    } else {
        let mut parts = prerelease.split('.');
        let channel = parts.next()?;
        let sequence = parts.next()?;
        if parts.next().is_some() || sequence.parse::<u64>().is_err() {
            return None;
        }
        match channel {
            "alpha" => "alpha",
            "beta" => "beta",
            "rc" => "rc",
            _ => return None,
        }
    };

    Some((version, channel))
}

fn workspace_version() -> Result<Version, String> {
    let manifest = std::fs::read_to_string(workspace_root().join("Cargo.toml"))
        .map_err(|error| format!("lecture du Cargo.toml racine impossible : {error}"))?;
    let value: toml::Value = toml::from_str(&manifest)
        .map_err(|error| format!("Cargo.toml racine invalide : {error}"))?;
    let version = value
        .get("workspace")
        .and_then(|workspace| workspace.get("package"))
        .and_then(|package| package.get("version"))
        .and_then(toml::Value::as_str)
        .ok_or("version [workspace.package] absente du Cargo.toml racine")?;
    Version::parse(version).map_err(|error| format!("version workspace invalide : {error}"))
}

fn check_tag(tag: &str) -> Result<&'static str, String> {
    let (version, channel) = parse_tag(tag).ok_or_else(|| {
        format!("tag invalide : {tag} (attendu vX.Y.Z ou vX.Y.Z-alpha.N / beta.N / rc.N)")
    })?;
    let workspace = workspace_version()?;
    if version.major != workspace.major
        || version.minor != workspace.minor
        || version.patch != workspace.patch
    {
        return Err(format!(
            "le tag {tag} ne correspond pas à la version du workspace ({workspace})"
        ));
    }
    if !workspace.pre.is_empty() {
        return Err("la version du workspace doit rester une version de base sans suffixe".into());
    }
    Ok(channel)
}

fn portable() -> Result<(), String> {
    if std::env::consts::ARCH != "x86_64" {
        return Err(format!(
            "la version portable est réservée à Windows x64 (architecture détectée : {})",
            std::env::consts::ARCH
        ));
    }

    let root = workspace_root();
    let exe_path = root.join("target/release/formetric.exe");
    let exe = std::fs::read(&exe_path)
        .map_err(|error| format!("lecture de {} impossible : {error}", exe_path.display()))?;
    if !is_x64_pe(&exe) {
        return Err("target/release/formetric.exe n'est pas un exécutable PE Windows x64".into());
    }

    let version = workspace_version()?;
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist)
        .map_err(|error| format!("création de dist impossible : {error}"))?;
    let final_path = dist.join("Formetric-Portable-x64.zip");
    let temp_path = dist.join("Formetric-Portable-x64.zip.tmp");
    let file = std::fs::File::create(&temp_path)
        .map_err(|error| format!("création du ZIP temporaire impossible : {error}"))?;
    let mut archive = zip::ZipWriter::new(file);

    zip_add(&mut archive, "Formetric.exe", &exe)?;
    for name in ["LICENSE", "CHANGELOG.md"] {
        let bytes = std::fs::read(root.join(name))
            .map_err(|error| format!("lecture de {name} impossible : {error}"))?;
        zip_add(&mut archive, name, &bytes)?;
    }
    let readme = format!(
        "Formetric {version} — version portable (Windows x64)\r\n\r\n\
         Lancez Formetric.exe directement, aucune installation requise.\r\n\
         Les réglages et l'historique sont stockés dans %LOCALAPPDATA%\\Formetric.\r\n\
         Licence MIT — https://github.com/Aevuno/Formetric\r\n"
    );
    zip_add(&mut archive, "LISEZMOI-PORTABLE.txt", readme.as_bytes())?;

    let file = archive
        .finish()
        .map_err(|error| format!("finalisation du ZIP impossible : {error}"))?;
    file.sync_all()
        .map_err(|error| format!("synchronisation du ZIP impossible : {error}"))?;
    replace_file(&temp_path, &final_path)
        .map_err(|error| format!("publication du ZIP portable impossible : {error}"))?;
    println!("{} généré.", final_path.display());
    Ok(())
}

fn zip_add<W: Write + Seek>(
    archive: &mut zip::ZipWriter<W>,
    name: &str,
    bytes: &[u8],
) -> Result<(), String> {
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    archive
        .start_file(name, options)
        .map_err(|error| format!("entrée ZIP {name} impossible : {error}"))?;
    archive
        .write_all(bytes)
        .map_err(|error| format!("écriture ZIP de {name} impossible : {error}"))
}

fn sums() -> Result<(), String> {
    let dist = workspace_root().join("dist");
    let names = ["Formetric-Setup-x64.exe", "Formetric-Portable-x64.zip"];
    let mut lines = String::new();

    for name in names {
        let path = dist.join(name);
        let bytes = std::fs::read(&path).map_err(|error| {
            format!(
                "artefact requis {} absent ou illisible : {error}",
                path.display()
            )
        })?;
        let digest = Sha256::digest(&bytes);
        lines.push_str(&format!("{digest:x}  {name}\n"));
    }

    let final_path = dist.join("SHA256SUMS.txt");
    let temp_path = dist.join("SHA256SUMS.txt.tmp");
    std::fs::write(&temp_path, lines)
        .map_err(|error| format!("écriture du fichier SHA-256 temporaire impossible : {error}"))?;
    replace_file(&temp_path, &final_path)
        .map_err(|error| format!("publication de SHA256SUMS.txt impossible : {error}"))?;
    println!("{} généré pour les deux artefacts.", final_path.display());
    Ok(())
}

fn replace_file(temp: &Path, destination: &Path) -> std::io::Result<()> {
    if destination.exists() {
        std::fs::remove_file(destination)?;
    }
    std::fs::rename(temp, destination)
}

fn is_x64_pe(bytes: &[u8]) -> bool {
    if bytes.get(0..2) != Some(b"MZ") {
        return false;
    }
    let Some(offset) = bytes.get(0x3c..0x40) else {
        return false;
    };
    let pe_offset =
        u32::from_le_bytes(offset.try_into().expect("taille du champ PE validée")) as usize;
    bytes
        .get(pe_offset..pe_offset.saturating_add(6))
        .is_some_and(|header| header == b"PE\0\0\x64\x86")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("check-tag") => match args.get(1) {
            Some(tag) => check_tag(tag).map(|channel| println!("{channel}")),
            None => Err("usage : cargo run -p xtask -- check-tag <tag>".into()),
        },
        Some("portable") => portable(),
        Some("sums") => sums(),
        _ => Err("usage : cargo run -p xtask -- <check-tag|portable|sums>".into()),
    };
    if let Err(error) = result {
        eprintln!("[xtask] {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{is_x64_pe, parse_tag};
    use sha2::{Digest, Sha256};

    #[test]
    fn accepte_les_canaux_semver_prevus() {
        assert_eq!(parse_tag("v0.2.0").unwrap().1, "stable");
        assert_eq!(parse_tag("v0.2.0-alpha.3").unwrap().1, "alpha");
        assert_eq!(parse_tag("v0.2.0-beta.1").unwrap().1, "beta");
        assert_eq!(parse_tag("v0.2.0-rc.2").unwrap().1, "rc");
    }

    #[test]
    fn rejette_les_tags_hors_semver_et_canaux_inconnus() {
        for tag in [
            "0.2.0",
            "v0.2",
            "v0.2.0-beta",
            "v0.2.0-beta.01",
            "v0.2.0-dev.1",
            "v0.2.0-rc.1+build.4",
            "vx.y.z",
        ] {
            assert!(parse_tag(tag).is_none(), "{tag}");
        }
    }

    #[test]
    fn reconnaît_seulement_une_image_pe_x64() {
        let mut pe = vec![0u8; 0x80 + 6];
        pe[0..2].copy_from_slice(b"MZ");
        pe[0x3c..0x40].copy_from_slice(&(0x80u32).to_le_bytes());
        pe[0x80..0x86].copy_from_slice(b"PE\0\0\x64\x86");
        assert!(is_x64_pe(&pe));
        assert!(!is_x64_pe(b"not an executable"));
    }

    #[test]
    fn sha256_vecteur_connu() {
        let digest = Sha256::digest(b"abc");
        assert_eq!(
            format!("{digest:x}"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
