//! Lecture STL complète (ASCII + binaire) et écriture binaire (démos, tests).
//! Les normales du fichier sont ignorées : elles sont recalculées depuis la
//! géométrie, plus fiable. Les triangles dégénérés ou non finis sont écartés.

use crate::error::{Error, Result};
use crate::mesh::{face_normal, Mesh};
use crate::MAX_TRIANGLES;

#[derive(Debug)]
pub struct StlOutcome {
    pub mesh: Mesh,
    pub ascii: bool,
    pub header_name: Option<String>,
    pub warnings: Vec<String>,
}

pub fn parse(
    bytes: &[u8],
    weld_rel: f64,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<StlOutcome> {
    if bytes.len() < 15 {
        return Err(Error::Format(
            "Fichier STL vide ou trop court pour contenir des triangles.".into(),
        ));
    }
    let (soup, ascii, header_name, mut warnings, skipped) = if is_binary(bytes) {
        parse_binary(bytes, progress)?
    } else {
        parse_ascii(bytes, progress)?
    };
    if soup.is_empty() {
        return Err(Error::Format(
            "Le fichier STL ne contient aucun triangle exploitable.".into(),
        ));
    }
    if skipped > 0 {
        warnings.push(format!(
            "{} facette(s) invalide(s) (coordonnées non finies) ont été ignorées.",
            skipped
        ));
    }
    let mut weld_progress = |p: f32| progress(0.70 + p * 0.30);
    let mesh = Mesh::from_soup(soup, weld_rel, &mut weld_progress)?;
    if mesh.dropped_degenerate > 0 {
        warnings.push(format!(
            "{} facette(s) dégénérée(s) (surface nulle) ont été ignorées.",
            mesh.dropped_degenerate
        ));
    }
    Ok(StlOutcome {
        mesh,
        ascii,
        header_name,
        warnings,
    })
}

fn is_binary(bytes: &[u8]) -> bool {
    if bytes.len() >= 84 {
        let n = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        let expected = 84 + n * 50;
        if n > 0 && bytes.len() == expected {
            return true;
        }
        let head = &bytes[..bytes.len().min(512)];
        let head_txt = String::from_utf8_lossy(head).to_ascii_lowercase();
        let looks_ascii = head_txt.trim_start().starts_with("solid") && head_txt.contains("facet");
        if !looks_ascii && n > 0 && bytes.len() >= expected {
            return true;
        }
    }
    false
}

fn f32_at(b: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

#[allow(clippy::type_complexity)]
fn parse_binary(
    bytes: &[u8],
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<(Vec<[[f32; 3]; 3]>, bool, Option<String>, Vec<String>, u64)> {
    let n = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
    if n == 0 {
        return Err(Error::Format("Le STL binaire annonce 0 triangle.".into()));
    }
    if n > MAX_TRIANGLES {
        return Err(Error::Format(format!(
            "Le maillage contient {} triangles (maximum {}). Réduisez la finesse à l'export.",
            n, MAX_TRIANGLES
        )));
    }
    let expected = 84 + n * 50;
    let mut warnings = Vec::new();
    if bytes.len() < expected {
        return Err(Error::Format(format!(
            "F STL binaire tronqué : {} triangles annoncés, mais le fichier s'arrête avant la fin.",
            n
        )));
    }
    if bytes.len() > expected {
        warnings.push("Des octets supplémentaires après les triangles ont été ignorés.".into());
    }
    let header_raw = &bytes[..80];
    let header_name = {
        let txt = String::from_utf8_lossy(header_raw);
        let t = txt.trim_matches(char::from(0)).trim().to_string();
        if !t.is_empty() && t.chars().all(|c| c.is_ascii_graphic() || c == ' ') {
            Some(t)
        } else {
            None
        }
    };
    let mut soup = Vec::with_capacity(n);
    let mut skipped = 0u64;
    for i in 0..n {
        if i % 8192 == 0 && !progress(0.05 + 0.65 * (i as f32 / n as f32)) {
            return Err(Error::Cancelled);
        }
        let off = 84 + i * 50;
        let mut t = [[0f32; 3]; 3];
        for (k, vertex) in t.iter_mut().enumerate() {
            let vo = off + 12 + k * 12;
            *vertex = [
                f32_at(bytes, vo),
                f32_at(bytes, vo + 4),
                f32_at(bytes, vo + 8),
            ];
        }
        if t.iter().flatten().any(|v| !v.is_finite()) {
            skipped += 1;
            continue;
        }
        soup.push(t);
    }
    Ok((soup, false, header_name, warnings, skipped))
}

#[allow(clippy::type_complexity)]
#[allow(clippy::manual_is_multiple_of)] // Compatible avec la version minimale Rust documentée.
fn parse_ascii(
    bytes: &[u8],
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<(Vec<[[f32; 3]; 3]>, bool, Option<String>, Vec<String>, u64)> {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = text.splitn(2, '\n');
    let first = lines.next().unwrap_or("").trim();
    let name = first
        .strip_prefix("solid")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let body = lines.next().unwrap_or("");
    let mut it = body.split_whitespace().peekable();
    let mut soup: Vec<[[f32; 3]; 3]> = Vec::new();
    let mut skipped = 0u64;

    fn expect<'a>(it: &mut impl Iterator<Item = &'a str>, want: &str) -> Result<()> {
        match it.next() {
            Some(t) if t.eq_ignore_ascii_case(want) => Ok(()),
            Some(t) => Err(Error::Format(format!(
                "Structure STL invalide : « {} » trouvé alors que « {} » était attendu.",
                t, want
            ))),
            None => Err(Error::Format(format!(
                "Fichier STL incomplet : « {} » attendu, fin de fichier atteinte.",
                want
            ))),
        }
    }
    fn num<'a>(it: &mut impl Iterator<Item = &'a str>) -> Result<f32> {
        let t = it.next().ok_or_else(|| {
            Error::Format("Fichier STL incomplet : un nombre est manquant.".into())
        })?;
        t.parse::<f32>()
            .map_err(|_| Error::Format(format!("Nombre invalide dans le STL : « {} ».", t)))
    }

    while let Some(tok) = it.next() {
        if soup.len() > MAX_TRIANGLES {
            return Err(Error::Format(format!(
                "Le maillage dépasse {} triangles. Réduisez la finesse à l'export.",
                MAX_TRIANGLES
            )));
        }
        if soup.len() % 4096 == 0
            && !progress(0.05 + 0.60 * (soup.len() as f32 / 200_000.0).min(0.60))
        {
            return Err(Error::Cancelled);
        }
        match tok.to_ascii_lowercase().as_str() {
            "facet" => {
                expect(&mut it, "normal")?;
                let _ = (num(&mut it)?, num(&mut it)?, num(&mut it)?);
                expect(&mut it, "outer")?;
                expect(&mut it, "loop")?;
                let mut t = [[0f32; 3]; 3];
                for v in &mut t {
                    expect(&mut it, "vertex")?;
                    v[0] = num(&mut it)?;
                    v[1] = num(&mut it)?;
                    v[2] = num(&mut it)?;
                }
                expect(&mut it, "endloop")?;
                expect(&mut it, "endfacet")?;
                if t.iter().flatten().any(|v| !v.is_finite()) {
                    skipped += 1;
                } else {
                    soup.push(t);
                }
            }
            "endsolid" => break,
            other => {
                return Err(Error::Format(format!(
                    "Mot-clé inattendu dans le STL : « {} ». Le fichier est-il bien un STL ASCII ?",
                    other
                )));
            }
        }
    }
    Ok((soup, true, name, Vec::new(), skipped))
}

/// Écriture STL binaire (utilisée par les modèles de démonstration et les tests).
pub fn write_binary_stl(soup: &[[[f32; 3]; 3]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(84 + soup.len() * 50);
    let mut header = [0u8; 80];
    let tag = b"Formetric - modele de demonstration";
    header[..tag.len()].copy_from_slice(tag);
    out.extend_from_slice(&header);
    out.extend_from_slice(&(soup.len() as u32).to_le_bytes());
    for t in soup {
        let n = face_normal(t[0], t[1], t[2]);
        for v in n {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for v in t {
            for c in v {
                out.extend_from_slice(&c.to_le_bytes());
            }
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_binaire() {
        let soup = vec![
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            [[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
        ];
        let bytes = write_binary_stl(&soup);
        let out = parse(&bytes, 1e-6, &mut |_| true).unwrap();
        assert!(!out.ascii);
        assert_eq!(out.mesh.triangles.len(), 2);
    }

    #[test]
    fn ascii_minimal() {
        let s = "solid test\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid test\n";
        let out = parse(s.as_bytes(), 1e-6, &mut |_| true).unwrap();
        assert!(out.ascii);
        assert_eq!(out.header_name.as_deref(), Some("test"));
        assert_eq!(out.mesh.triangles.len(), 1);
    }

    #[test]
    fn ascii_invalide_message_clair() {
        let s = "solid x\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\n";
        let e = parse(s.as_bytes(), 1e-6, &mut |_| true).unwrap_err();
        assert!(matches!(e, Error::Format(_)));
    }
}
