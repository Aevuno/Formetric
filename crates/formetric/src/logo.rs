//! Logo Formetric rasterisé en pur Rust, partagé par la fenêtre et le build.

fn sample(x: f32, y: f32) -> [u8; 4] {
    let in_quad = |quad: &[(f32, f32); 4]| {
        let mut sign = 0.0f32;
        for i in 0..4 {
            let (ax, ay) = quad[i];
            let (bx, by) = quad[(i + 1) % 4];
            let cross = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
            if cross.abs() < 1e-6 {
                continue;
            }
            if sign == 0.0 {
                sign = cross.signum();
            } else if cross.signum() != sign {
                return false;
            }
        }
        true
    };

    let radius = 14.0f32;
    let cx = x.clamp(radius, 64.0 - radius);
    let cy = y.clamp(radius, 64.0 - radius);
    let distance = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
    let in_background = (0.0..=64.0).contains(&x)
        && (0.0..=64.0).contains(&y)
        && (distance <= radius
            || (radius..=64.0 - radius).contains(&x)
            || (radius..=64.0 - radius).contains(&y));

    if !in_background {
        return [0, 0, 0, 0];
    }

    let top = [(32.0, 8.0), (54.0, 20.0), (32.0, 32.0), (10.0, 20.0)];
    let left = [(10.0, 20.0), (32.0, 32.0), (32.0, 56.0), (10.0, 44.0)];
    let right = [(32.0, 32.0), (54.0, 20.0), (54.0, 44.0), (32.0, 56.0)];

    if in_quad(&left) {
        [24, 140, 128, 255]
    } else if in_quad(&right) {
        [70, 110, 220, 255]
    } else if in_quad(&top) {
        [47, 214, 195, 255]
    } else {
        [14, 18, 28, 255]
    }
}

/// Rasterise une icône carrée en RGBA non prémultiplié avec un suréchantillonnage 2×2.
pub fn rgba(size: u32) -> Vec<u8> {
    let pixel_count = (size as usize).saturating_mul(size as usize);
    let mut output = vec![0; pixel_count.saturating_mul(4)];
    if size == 0 {
        return output;
    }

    let scale = 64.0 / size as f32;
    for py in 0..size {
        for px in 0..size {
            let mut sum = [0u32; 4];
            for oy in 0..2 {
                for ox in 0..2 {
                    let x = (px as f32 + 0.25 + 0.5 * ox as f32) * scale;
                    let y = (py as f32 + 0.25 + 0.5 * oy as f32) * scale;
                    for (dst, src) in sum.iter_mut().zip(sample(x, y)) {
                        *dst += u32::from(src);
                    }
                }
            }
            let start = ((py * size + px) * 4) as usize;
            for (dst, value) in output[start..start + 4].iter_mut().zip(sum) {
                *dst = (value / 4) as u8;
            }
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::rgba;

    #[test]
    fn produit_une_image_rgba_de_la_taille_demandee() {
        let image = rgba(64);
        assert_eq!(image.len(), 64 * 64 * 4);
        assert_eq!(image[3], 0, "le coin arrondi doit rester transparent");
        assert_eq!(image[(48 * 64 + 40) * 4 + 3], 255);
    }

    #[test]
    fn taille_nulle_ne_divise_pas_par_zero() {
        assert!(rgba(0).is_empty());
    }
}
