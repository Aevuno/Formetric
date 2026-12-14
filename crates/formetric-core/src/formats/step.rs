//! Lecture STEP (ISO 10303-21) — périmètre V1, honnête et utile :
//! en-tête (nom, auteur, schéma AP), unités, produits, topologie (solides,
//! faces, arêtes), et tous les CARTESIAN_POINT pour une enveloppe approximative.
//!
//! Pas d'évaluation B-rep dans cette version : le maillage des surfaces STEP
//! nécessitera un noyau géométrique (Truck, derrière le trait prévu en V2).

use std::collections::HashMap;

use crate::error::{Error, Result};
use crate::math::V3;
use crate::units::Unit;

const MAX_STORED_POINTS: usize = 300_000;

#[derive(Debug, Clone)]
pub struct StepData {
    pub file_name: Option<String>,
    pub timestamp: Option<String>,
    pub authors: Vec<String>,
    pub organization: Option<String>,
    pub description: Vec<String>,
    pub schema_raw: Option<String>,
    pub schema_label: String,
    pub unit: Unit,
    pub tolerance: Option<f64>,
    pub counts: Vec<(String, u64)>,
    pub total_entities: u64,
    pub solids: u64,
    pub faces: u64,
    pub edge_curves: u64,
    pub vertex_points: u64,
    pub products: Vec<String>,
    pub assembly_links: u64,
    pub points: Vec<[f64; 3]>,
    pub point_count_total: u64,
    pub bounds: Option<(V3, V3)>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    Str(String),
    Real(f64),
    Int(i64),
    Enum(String),
    Ref(u64),
    List(Vec<Arg>),
    Typed(String, Vec<Arg>),
    Omitted,
    Derived,
    Other(String),
}

// ---------------------------------------------------------------------------
// Analyseur d'arguments STEP (descente récursive, gère '' et \X\ / \X2\ / \X4\)
// ---------------------------------------------------------------------------

struct ArgParser<'a> {
    s: &'a [u8],
    i: usize,
}

impl<'a> ArgParser<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            s: s.as_bytes(),
            i: 0,
        }
    }
    fn ws(&mut self) {
        loop {
            while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
                self.i += 1;
            }
            if self.i + 1 < self.s.len() && self.s[self.i] == b'/' && self.s[self.i + 1] == b'*' {
                self.i += 2;
                while self.i + 1 < self.s.len()
                    && !(self.s[self.i] == b'*' && self.s[self.i + 1] == b'/')
                {
                    self.i += 1;
                }
                self.i = (self.i + 2).min(self.s.len());
            } else {
                break;
            }
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.ws();
        self.s.get(self.i).copied()
    }
    fn value(&mut self) -> Result<Arg> {
        match self.peek() {
            None => Err(Error::Format("Argument STEP incomplet.".into())),
            Some(b'$') => {
                self.i += 1;
                Ok(Arg::Omitted)
            }
            Some(b'*') => {
                self.i += 1;
                Ok(Arg::Derived)
            }
            Some(b'\'') => self.string().map(Arg::Str),
            Some(b'#') => {
                self.i += 1;
                let start = self.i;
                while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
                    self.i += 1;
                }
                let n = std::str::from_utf8(&self.s[start..self.i])
                    .unwrap_or("0")
                    .parse::<u64>()
                    .unwrap_or(0);
                Ok(Arg::Ref(n))
            }
            Some(b'(') => {
                self.i += 1;
                let mut items = Vec::new();
                loop {
                    match self.peek() {
                        Some(b')') => {
                            self.i += 1;
                            break;
                        }
                        None => {
                            return Err(Error::Format("Parenthèse non fermée dans le STEP.".into()))
                        }
                        _ => {
                            items.push(self.value()?);
                            match self.peek() {
                                Some(b',') => {
                                    self.i += 1;
                                }
                                Some(b')') => {
                                    self.i += 1;
                                    break;
                                }
                                Some(c)
                                    if c.is_ascii_alphabetic()
                                        && matches!(items.last(), Some(Arg::Typed(_, _))) =>
                                {
                                    // ISO 10303 complex instances place typed
                                    // entity calls next to each other without commas.
                                }
                                _ => {
                                    return Err(Error::Format(
                                        "Liste STEP mal formée (virgule attendue).".into(),
                                    ))
                                }
                            }
                        }
                    }
                }
                Ok(Arg::List(items))
            }
            Some(b'.') if !self.s.get(self.i + 1).is_some_and(u8::is_ascii_digit) => {
                self.i += 1;
                let start = self.i;
                while self.i < self.s.len() && self.s[self.i] != b'.' {
                    self.i += 1;
                }
                let name = String::from_utf8_lossy(&self.s[start..self.i]).to_string();
                if self.i < self.s.len() {
                    self.i += 1;
                }
                Ok(Arg::Enum(name.to_ascii_uppercase()))
            }
            Some(c) if c.is_ascii_alphabetic() || c == b'_' || c == b'!' => {
                let start = self.i;
                while self.i < self.s.len()
                    && (self.s[self.i].is_ascii_alphanumeric()
                        || self.s[self.i] == b'_'
                        || self.s[self.i] == b'!')
                {
                    self.i += 1;
                }
                let name = String::from_utf8_lossy(&self.s[start..self.i]).to_ascii_uppercase();
                if self.peek() == Some(b'(') {
                    if let Arg::List(items) = self.value()? {
                        return Ok(Arg::Typed(name, items));
                    }
                }
                Ok(Arg::Other(name))
            }
            Some(c) if c.is_ascii_digit() || c == b'.' || c == b'+' || c == b'-' => {
                let start = self.i;
                while self.i < self.s.len()
                    && (self.s[self.i].is_ascii_digit()
                        || matches!(self.s[self.i], b'.' | b'+' | b'-' | b'e' | b'E'))
                {
                    self.i += 1;
                }
                let raw = String::from_utf8_lossy(&self.s[start..self.i]).to_string();
                let mut norm = raw.clone();
                if norm.starts_with('.') {
                    norm.insert(0, '0');
                }
                if norm.starts_with("-.") {
                    norm.insert(1, '0');
                }
                if let Some(pos) = norm.find(['e', 'E']) {
                    if pos > 0 && norm.as_bytes()[pos - 1] == b'.' {
                        norm.insert(pos, '0');
                    }
                } else if norm.ends_with('.') {
                    norm.push('0');
                }
                if raw.contains('.') || raw.contains('e') || raw.contains('E') {
                    norm.parse::<f64>()
                        .map(Arg::Real)
                        .map_err(|_| Error::Format(format!("Nombre STEP invalide : « {} ».", raw)))
                } else {
                    norm.parse::<i64>()
                        .map(Arg::Int)
                        .map_err(|_| Error::Format(format!("Entier STEP invalide : « {} ».", raw)))
                }
            }
            Some(c) => Err(Error::Format(format!(
                "Caractère inattendu dans les arguments STEP : « {} ».",
                c as char
            ))),
        }
    }
    fn string(&mut self) -> Result<String> {
        self.i += 1; // quote ouvrante
        let mut out: Vec<u8> = Vec::new();
        while self.i < self.s.len() {
            let c = self.s[self.i];
            if c == b'\'' {
                if self.s.get(self.i + 1) == Some(&b'\'') {
                    out.push(b'\'');
                    self.i += 2;
                    continue;
                }
                self.i += 1;
                return Ok(String::from_utf8_lossy(&out).to_string());
            }
            if c == b'\\' {
                let rest = &self.s[self.i..];
                if rest.starts_with(b"\\X\\") && rest.len() >= 9 {
                    if let Some(ch) = hex4(&rest[3..7]) {
                        push_char(&mut out, ch);
                        self.i += 8;
                        continue;
                    }
                }
                if rest.starts_with(b"\\X2\\") {
                    self.i += 4;
                    while self.i + 4 <= self.s.len() && !self.s[self.i..].starts_with(b"\\X0\\") {
                        if let Some(ch) = hex4(&self.s[self.i..self.i + 4]) {
                            push_char(&mut out, ch);
                        }
                        self.i += 4;
                    }
                    if self.s[self.i..].starts_with(b"\\X0\\") {
                        self.i += 4;
                    }
                    continue;
                }
                if rest.starts_with(b"\\X4\\") && rest.len() >= 13 {
                    if let Ok(v) =
                        u32::from_str_radix(std::str::from_utf8(&rest[3..11]).unwrap_or(""), 16)
                    {
                        if let Some(ch) = char::from_u32(v) {
                            push_char(&mut out, ch);
                        }
                        self.i += 12;
                        continue;
                    }
                }
            }
            out.push(c);
            self.i += 1;
        }
        Err(Error::Format(
            "Chaîne STEP non fermée (apostrophe manquante).".into(),
        ))
    }
}

fn hex4(b: &[u8]) -> Option<char> {
    u32::from_str_radix(std::str::from_utf8(b).ok()?, 16)
        .ok()
        .and_then(char::from_u32)
}
fn push_char(out: &mut Vec<u8>, ch: char) {
    let mut buf = [0u8; 4];
    out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
}

// ---------------------------------------------------------------------------
// Découpage en instructions (gestion des chaînes et commentaires /* … */)
// ---------------------------------------------------------------------------

struct StmtScanner<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> StmtScanner<'a> {
    fn new(s: &'a str) -> Self {
        Self { s, i: 0 }
    }
    fn next_stmt(&mut self) -> Option<&'a str> {
        let b = self.s.as_bytes();
        // espace + commentaires
        loop {
            while self.i < b.len() && b[self.i].is_ascii_whitespace() {
                self.i += 1;
            }
            if self.i + 1 < b.len() && b[self.i] == b'/' && b[self.i + 1] == b'*' {
                self.i += 2;
                while self.i + 1 < b.len() && !(b[self.i] == b'*' && b[self.i + 1] == b'/') {
                    self.i += 1;
                }
                self.i = (self.i + 2).min(b.len());
            } else {
                break;
            }
        }
        if self.i >= b.len() {
            return None;
        }
        let start = self.i;
        let mut in_str = false;
        while self.i < b.len() {
            let c = b[self.i];
            if in_str {
                if c == b'\'' {
                    if b.get(self.i + 1) == Some(&b'\'') {
                        self.i += 2;
                        continue;
                    }
                    in_str = false;
                }
                self.i += 1;
            } else if c == b'\'' {
                in_str = true;
                self.i += 1;
            } else if c == b'/' && b.get(self.i + 1) == Some(&b'*') {
                self.i += 2;
                while self.i + 1 < b.len() && !(b[self.i] == b'*' && b[self.i + 1] == b'/') {
                    self.i += 1;
                }
                self.i = (self.i + 2).min(b.len());
            } else if c == b';' {
                let st = &self.s[start..self.i];
                self.i += 1;
                return Some(st);
            } else {
                self.i += 1;
            }
        }
        let st = &self.s[start..];
        self.i = b.len();
        if st.trim().is_empty() {
            None
        } else {
            Some(st)
        }
    }
}

fn split_entity(stmt: &str) -> Option<(String, Vec<Arg>)> {
    let open = stmt.find('(')?;
    let name = stmt[..open].trim().to_ascii_uppercase();
    let close = stmt.rfind(')')?;
    if close < open {
        return None;
    }
    let mut p = ArgParser::new(&stmt[open..=close]);
    match p.value().ok()? {
        Arg::List(items) => Some((name, items)),
        _ => None,
    }
}

fn strings_of(a: &Arg) -> Vec<String> {
    match a {
        Arg::Str(s) => vec![s.clone()],
        Arg::List(items) => items
            .iter()
            .filter_map(|x| match x {
                Arg::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => vec![],
    }
}

// ---------------------------------------------------------------------------
// Parsing principal
// ---------------------------------------------------------------------------

#[allow(clippy::manual_is_multiple_of)] // Compatible avec la version minimale Rust documentée.
pub fn parse(bytes: &[u8], progress: &mut dyn FnMut(f32) -> bool) -> Result<StepData> {
    let text = String::from_utf8_lossy(bytes);
    let text = text.trim_start_matches('\u{feff}');
    let head: String = text
        .chars()
        .take(256)
        .collect::<String>()
        .to_ascii_uppercase();
    if !head.contains("ISO-10303-21") {
        return Err(Error::Format(
            "Ce fichier n'est pas un STEP valide : l'en-tête ISO-10303-21 est absent.".into(),
        ));
    }

    let mut data = StepData {
        file_name: None,
        timestamp: None,
        authors: vec![],
        organization: None,
        description: vec![],
        schema_raw: None,
        schema_label: "Schéma inconnu".into(),
        unit: Unit::Unknown,
        tolerance: None,
        counts: vec![],
        total_entities: 0,
        solids: 0,
        faces: 0,
        edge_curves: 0,
        vertex_points: 0,
        products: vec![],
        assembly_links: 0,
        points: vec![],
        point_count_total: 0,
        bounds: None,
        warnings: vec![],
    };
    let mut counts: HashMap<String, u64> = HashMap::new();
    let mut mn = V3::new(f64::MAX, f64::MAX, f64::MAX);
    let mut mx = V3::new(f64::MIN, f64::MIN, f64::MIN);
    let mut mode = 0u8; // 0 hors section, 1 HEADER, 2 DATA
    let mut saw_data = false;
    let mut saw_end = false;
    let mut unit_set = false;
    let mut scanner = StmtScanner::new(text);
    let total_len = text.len().max(1);
    let mut stmt_index = 0u64;

    while let Some(stmt) = scanner.next_stmt() {
        stmt_index += 1;
        if stmt_index % 2048 == 0 && !progress(scanner.i as f32 / total_len as f32) {
            return Err(Error::Cancelled);
        }
        let t = stmt.trim();
        let up = t.to_ascii_uppercase();
        if up == "ISO-10303-21" {
            continue;
        }
        if up == "HEADER" {
            mode = 1;
            continue;
        }
        if up.starts_with("DATA") {
            mode = 2;
            saw_data = true;
            continue;
        }
        if up == "ENDSEC" {
            mode = 0;
            continue;
        }
        if up == "END-ISO-10303-21" {
            saw_end = true;
            break;
        }

        match mode {
            1 => {
                if let Some((name, args)) = split_entity(t) {
                    match name.as_str() {
                        "FILE_DESCRIPTION" => {
                            if let Some(a) = args.first() {
                                data.description = strings_of(a);
                            }
                        }
                        "FILE_NAME" => {
                            let strs: Vec<&Arg> = args.iter().collect();
                            if let Some(Arg::Str(s)) = strs.first().copied() {
                                data.file_name = Some(s.clone());
                            }
                            if let Some(Arg::Str(s)) = args.get(1) {
                                data.timestamp = Some(s.clone());
                            }
                            if let Some(a) = args.get(2) {
                                data.authors = strings_of(a);
                            }
                            if let Some(a) = args.get(3) {
                                data.organization = strings_of(a).into_iter().next();
                            }
                        }
                        "FILE_SCHEMA" => {
                            if let Some(a) = args.first() {
                                if let Some(s) = strings_of(a).into_iter().next() {
                                    data.schema_label = schema_label(&s);
                                    data.schema_raw = Some(s);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                if !t.starts_with('#') {
                    continue;
                }
                let Some(eq) = t.find('=') else { continue };
                let rhs = t[eq + 1..].trim();
                if rhs.starts_with('(') {
                    // instance complexe : #1 = ( NOM(...) NOM(...) );
                    let mut p = ArgParser::new(rhs);
                    if let Ok(Arg::List(items)) = p.value() {
                        for it in items {
                            if let Arg::Typed(name, args) = it {
                                dispatch(
                                    &name,
                                    &args,
                                    &mut data,
                                    &mut counts,
                                    &mut mn,
                                    &mut mx,
                                    &mut unit_set,
                                );
                            }
                        }
                    }
                } else if let Some((name, args)) = split_entity(rhs) {
                    dispatch(
                        &name,
                        &args,
                        &mut data,
                        &mut counts,
                        &mut mn,
                        &mut mx,
                        &mut unit_set,
                    );
                }
            }
            _ => {}
        }
    }

    if !saw_data {
        return Err(Error::Format(
            "Aucune section DATA trouvée : ce STEP ne contient pas de données géométriques.".into(),
        ));
    }
    if !saw_end {
        data.warnings.push(
            "Le fichier semble tronqué (fin ISO-10303-21 absente). Les données lues sont conservées.".into(),
        );
    }
    if data.point_count_total > MAX_STORED_POINTS as u64 {
        data.warnings.push(format!(
            "Nuage de points limité à {} pour l'affichage ; l'enveloppe couvre tous les points.",
            MAX_STORED_POINTS
        ));
    }
    if data.unit == Unit::Unknown {
        data.warnings.push(
            "Unité non reconnue dans le fichier : les valeurs sont affichées en unités du fichier."
                .into(),
        );
    }
    if data.point_count_total == 0 && data.solids == 0 {
        data.warnings
            .push("Aucune géométrie exploitable détectée dans ce STEP.".into());
    }

    data.total_entities = counts.values().sum();
    data.solids = [
        "MANIFOLD_SOLID_BREP",
        "BREP_WITH_VOIDS",
        "FACETED_BREP",
        "CSG_SOLID",
    ]
    .iter()
    .map(|k| counts.get(*k).copied().unwrap_or(0))
    .sum();
    data.faces = counts.get("ADVANCED_FACE").copied().unwrap_or(0)
        + counts.get("FACE_SURFACE").copied().unwrap_or(0);
    data.edge_curves = counts.get("EDGE_CURVE").copied().unwrap_or(0);
    data.vertex_points = counts.get("VERTEX_POINT").copied().unwrap_or(0);
    data.assembly_links = counts
        .get("NEXT_ASSEMBLY_USAGE_OCCURRENCE")
        .copied()
        .unwrap_or(0);
    let mut cv: Vec<(String, u64)> = counts.into_iter().collect();
    cv.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    cv.truncate(14);
    data.counts = cv;
    if data.point_count_total > 0 {
        data.bounds = Some((mn, mx));
    }
    progress(1.0);
    Ok(data)
}

#[allow(clippy::too_many_arguments)]
fn dispatch(
    name: &str,
    args: &[Arg],
    data: &mut StepData,
    counts: &mut HashMap<String, u64>,
    mn: &mut V3,
    mx: &mut V3,
    unit_set: &mut bool,
) {
    *counts.entry(name.to_string()).or_insert(0) += 1;
    match name {
        "CARTESIAN_POINT" => {
            if let Some(Arg::List(coords)) = args.get(1) {
                let mut p = [0f64; 3];
                let mut ok = coords.len() >= 2;
                for (k, a) in coords.iter().take(3).enumerate() {
                    match a {
                        Arg::Real(v) => p[k] = *v,
                        Arg::Int(v) => p[k] = *v as f64,
                        _ => ok = false,
                    }
                }
                if ok {
                    data.point_count_total += 1;
                    let v = V3::new(p[0], p[1], p[2]);
                    *mn = mn.min(v);
                    *mx = mx.max(v);
                    if data.points.len() < MAX_STORED_POINTS {
                        data.points.push(p);
                    }
                }
            }
        }
        "PRODUCT" => {
            if let Some(Arg::Str(s)) = args.get(1) {
                if !data.products.contains(s) && data.products.len() < 64 {
                    data.products.push(s.clone());
                }
            }
        }
        "SI_UNIT" => {
            let prefix = match args.first() {
                Some(Arg::Enum(e)) => e.as_str(),
                _ => "",
            };
            let base = match args.get(1) {
                Some(Arg::Enum(e)) => e.as_str(),
                _ => "",
            };
            if base == "METRE" && !*unit_set {
                data.unit = match prefix {
                    "MILLI" => Unit::Mm,
                    "CENTI" => Unit::Cm,
                    "" => Unit::M,
                    _ => Unit::Unknown,
                };
                if data.unit != Unit::Unknown {
                    *unit_set = true;
                }
            }
        }
        "CONVERSION_BASED_UNIT" => {
            if let Some(Arg::Str(s)) = args.first() {
                if s.eq_ignore_ascii_case("INCH") && !*unit_set {
                    data.unit = Unit::Inch;
                    *unit_set = true;
                }
            }
        }
        "UNCERTAINTY_MEASURE_WITH_UNIT" => {
            if let Some(Arg::Typed(t, inner)) = args.first() {
                if t == "LENGTH_MEASURE" {
                    if let Some(Arg::Real(v)) = inner.first() {
                        data.tolerance = Some(*v);
                    }
                }
            }
        }
        _ => {}
    }
}

fn schema_label(raw: &str) -> String {
    let u = raw.to_ascii_uppercase();
    if u.contains("AP242") || u.contains("MANAGED_MODEL_BASED") {
        "AP242 — conception mécanique".into()
    } else if u.contains("AUTOMOTIVE_DESIGN") {
        "AP214 — conception automobile".into()
    } else if u.contains("CONFIG_CONTROL_DESIGN") {
        "AP203 — configuration".into()
    } else {
        format!("Schéma : {}", raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_types() {
        let mut p =
            ArgParser::new("('It''s', 1.E-06, .MILLI., #12, (0., .5, -2.5), LENGTH_MEASURE(3.))");
        let Arg::List(items) = p.value().unwrap() else {
            panic!()
        };
        assert_eq!(items[0], Arg::Str("It's".into()));
        assert_eq!(items[1], Arg::Real(1e-6));
        assert_eq!(items[2], Arg::Enum("MILLI".into()));
        assert_eq!(items[3], Arg::Ref(12));
        assert_eq!(
            items[5],
            Arg::Typed("LENGTH_MEASURE".into(), vec![Arg::Real(3.0)])
        );
        if let Arg::List(c) = &items[4] {
            assert_eq!(c[1], Arg::Real(0.5));
        } else {
            panic!()
        }
    }

    #[test]
    fn echappement_unicode() {
        let mut p = ArgParser::new(r"'C\X2\00E9\X0\ble'");
        assert_eq!(p.value().unwrap(), Arg::Str("Céble".into()));
    }
}
