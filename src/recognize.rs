//! Compare visible, coloured achievement icons with the player's local textures.
//! Never write matches to the progress file without confirmation.
use image::{
    RgbImage,
    imageops::{FilterType, resize},
};
use std::{collections::BTreeSet, path::PathBuf};
fn dist(a: &[u8], b: &[u8], cut: u32) -> u32 {
    let mut v = 0;
    for (x, y) in a.iter().zip(b) {
        v += x.abs_diff(*y) as u32;
        if v > cut {
            break;
        }
    }
    v
}
pub fn detect(bytes: Vec<u8>, dir: PathBuf, keys: Vec<String>) -> Vec<String> {
    let Ok(img) = image::load_from_memory(&bytes) else {
        return vec![];
    };
    let raw = if img.width() > 1540 || img.height() > 1080 {
        img.thumbnail(1540, 1080)
    } else {
        img
    }
    .to_rgb8();
    let mut templates = vec![];
    for key in keys {
        let Ok(img) = image::open(dir.join(format!("{key}.png"))) else {
            continue;
        };
        for ratio in [1., 1.35] {
            let h = img.height();
            let w = ((h as f32 * ratio) as u32).min(img.width());
            if w > img.width() {
                continue;
            }
            let tile = img.crop_imm((img.width() - w) / 2, 0, w, h).to_rgb8();
            templates.push((
                key.clone(),
                ratio,
                resize(&tile, 6, 6, FilterType::Triangle).into_raw(),
                resize(&tile, 12, 12, FilterType::Triangle).into_raw(),
            ));
        }
    }
    let mut found = BTreeSet::new();
    for size in [
        20, 23, 26, 29, 32, 36, 40, 45, 50, 56, 63, 71, 80, 90, 101, 114, 128, 144,
    ] {
        if size > raw.height() {
            break;
        }
        for ratio in [1., 1.35] {
            let w = (raw.width() as f32 * 6. / (size as f32 * ratio)) as u32;
            let h = raw.height() * 6 / size;
            if w < 6 || h < 6 {
                continue;
            }
            let small = resize(&raw, w, h, FilterType::Triangle);
            search(&raw, &small, &templates, ratio, &mut found)
        }
    }
    found.into_iter().collect()
}
type Template = (String, f32, Vec<u8>, Vec<u8>);
fn search(
    raw: &RgbImage,
    small: &RgbImage,
    templates: &[Template],
    ratio: f32,
    found: &mut BTreeSet<String>,
) {
    let (w, h) = small.dimensions();
    let pixels = small.as_raw();
    let mut sample = [0u8; 108];
    for y in 0..=h - 6 {
        for x in 0..=w - 6 {
            let mut color = 0;
            for j in 0..6 {
                let start = (((y + j) * w + x) * 3) as usize;
                let off = j as usize * 18;
                sample[off..off + 18].copy_from_slice(&pixels[start..start + 18]);
                for p in pixels[start..start + 18].as_chunks::<3>().0 {
                    color += p[0].abs_diff(p[1]) as u32 + p[1].abs_diff(p[2]) as u32
                }
            }
            if color < 36 * 32 {
                continue;
            }
            let mut best = 108 * 24;
            let mut matching = None;
            for (key, r, t, fine) in templates {
                if *r != ratio || dist(&sample[42..48], &t[42..48], 150) > 150 {
                    continue;
                }
                let score = dist(&sample, t, best);
                if score < best {
                    best = score;
                    matching = Some((key, fine))
                }
            }
            if let Some((k, fine)) = matching {
                if found.contains(k) {
                    continue;
                }
                let dx = raw.width() as f32 / w as f32;
                let dy = raw.height() as f32 / h as f32;
                let a = (dx * 6.).round() as u32;
                let b = (dy * 6.).round() as u32;
                for (sx, sy) in [
                    (0., 0.),
                    (-0.33, 0.),
                    (0.33, 0.),
                    (0., -0.33),
                    (0., 0.33),
                    (-0.33, -0.33),
                    (0.33, 0.33),
                    (-0.33, 0.33),
                    (0.33, -0.33),
                ] {
                    let left = ((x as f32 + sx) * dx).round() as u32;
                    let top = ((y as f32 + sy) * dy).round() as u32;
                    if left + a > raw.width() || top + b > raw.height() {
                        continue;
                    }
                    let crop = image::imageops::crop_imm(raw, left, top, a, b);
                    let cmp = resize(&*crop, 12, 12, FilterType::Triangle);
                    if dist(cmp.as_raw(), fine, 432 * 13) < 432 * 13 {
                        found.insert(k.clone());
                        break;
                    }
                }
            }
        }
    }
}
