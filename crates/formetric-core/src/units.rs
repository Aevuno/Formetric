//! Unités, conversions et formatage numérique français (« 12 345,7 mm »).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unit {
    Mm,
    Cm,
    M,
    Inch,
    Unknown,
}

impl Unit {
    pub fn label(self) -> &'static str {
        match self {
            Unit::Mm => "mm",
            Unit::Cm => "cm",
            Unit::M => "m",
            Unit::Inch => "po",
            Unit::Unknown => "u",
        }
    }
    pub fn name_fr(self) -> &'static str {
        match self {
            Unit::Mm => "millimètres",
            Unit::Cm => "centimètres",
            Unit::M => "mètres",
            Unit::Inch => "pouces",
            Unit::Unknown => "unités du fichier",
        }
    }
    /// Facteur de conversion vers le millimètre, si connu.
    pub fn to_mm(self) -> Option<f64> {
        match self {
            Unit::Mm => Some(1.0),
            Unit::Cm => Some(10.0),
            Unit::M => Some(1000.0),
            Unit::Inch => Some(25.4),
            Unit::Unknown => None,
        }
    }
    pub fn cube_label(self) -> String {
        format!("{}³", self.label())
    }
    pub fn square_label(self) -> String {
        format!("{}²", self.label())
    }
}

/// Formatage français : espace fine insécable pour les milliers, virgule décimale.
pub fn fmt_num(v: f64, decimals: usize) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let s = format!("{:.*}", decimals, v.abs());
    let (int_part, frac) = match s.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (s.as_str(), None),
    };
    let mut grouped = String::new();
    for (i, ch) in int_part.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            grouped.push('\u{202F}');
        }
        grouped.push(ch);
    }
    let grouped: String = grouped.chars().rev().collect();
    let mut out = String::new();
    if v < 0.0 {
        out.push('-');
    }
    out.push_str(&grouped);
    if let Some(f) = frac {
        out.push(',');
        out.push_str(f);
    }
    out
}

/// Longueur lisible : « 120,0 mm ».
pub fn smart_len(v: f64, unit: Unit) -> String {
    let dec = if v.abs() >= 100.0 { 1 } else { 2 };
    format!("{} {}", fmt_num(v, dec), unit.label())
}

fn human_mm3(mm3: f64) -> String {
    if mm3 < 1000.0 {
        format!("{} mm³", fmt_num(mm3, 1))
    } else if mm3 < 1e9 {
        format!("{} cm³", fmt_num(mm3 / 1000.0, 2))
    } else {
        format!("{} m³", fmt_num(mm3 / 1e9, 3))
    }
}

fn human_mm2(mm2: f64) -> String {
    if mm2 < 100.0 {
        format!("{} mm²", fmt_num(mm2, 1))
    } else if mm2 < 1e6 {
        format!("{} cm²", fmt_num(mm2 / 100.0, 2))
    } else {
        format!("{} m²", fmt_num(mm2 / 1e6, 3))
    }
}

/// Volume : valeur principale dans l'unité du fichier + équivalent lisible si connu.
pub fn volume_strings(v_unit3: f64, unit: Unit) -> (String, Option<String>) {
    let primary = format!("{} {}", fmt_num(v_unit3, 1), unit.cube_label());
    let secondary = unit.to_mm().map(|f| {
        let mm3 = v_unit3 * f * f * f;
        format!("≈ {}", human_mm3(mm3))
    });
    (primary, secondary)
}

/// Surface : valeur principale + équivalent lisible si connu.
pub fn area_strings(v_unit2: f64, unit: Unit) -> (String, Option<String>) {
    let primary = format!("{} {}", fmt_num(v_unit2, 1), unit.square_label());
    let secondary = unit.to_mm().map(|f| {
        let mm2 = v_unit2 * f * f;
        format!("≈ {}", human_mm2(mm2))
    });
    (primary, secondary)
}

/// Taille de fichier lisible.
pub fn fmt_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} o", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{} Ko", fmt_num(bytes as f64 / 1024.0, 0))
    } else {
        format!("{} Mo", fmt_num(bytes as f64 / (1024.0 * 1024.0), 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_francais() {
        assert_eq!(fmt_num(12345.678, 1), "12\u{202F}345,7");
        assert_eq!(fmt_num(-42.0, 0), "-42");
        assert_eq!(fmt_num(0.5, 2), "0,50");
    }

    #[test]
    fn conversions_volume() {
        let (p, s) = volume_strings(8000.0, Unit::Mm);
        assert!(p.contains("mm³"));
        assert_eq!(s.unwrap(), "≈ 8,00 cm³");
        assert!(volume_strings(10.0, Unit::Unknown).1.is_none());
    }

    #[test]
    fn pouces_vers_mm() {
        assert_eq!(Unit::Inch.to_mm(), Some(25.4));
    }
}
