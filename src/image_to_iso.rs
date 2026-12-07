use crate::minutia::{Minutia, MinutiaType};
use crate::template::MAXIMUM_MINUTIAE;
use crate::template_iso19794_2_2005::MAGIC_VERSION;
use image::GrayImage;
use std::path::Path;

/// Default resolution in pixels per centimeter (500 DPI ≈ 197 ppcm).
pub const DEFAULT_PPCM: u16 = 197;

/// Convert a JPG/PNG (or other supported image) file directly into an ISO 19794-2:2005 binary template.
pub fn convert_image_file_to_iso<P: AsRef<Path>>(path: P) -> Result<Vec<u8>, String> {
    let img = image::open(path).map_err(|e| format!("Failed to open image: {e}"))?;
    let gray = img.to_luma8();
    Ok(convert_gray_image_to_iso(&gray))
}

/// Convert raw encoded image bytes (JPG/PNG) into an ISO 19794-2:2005 binary template.
pub fn convert_image_bytes_to_iso(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let img = image::load_from_memory(bytes).map_err(|e| format!("Failed to decode image: {e}"))?;
    let gray = img.to_luma8();
    Ok(convert_gray_image_to_iso(&gray))
}

/// Extract minutiae from an 8-bit grayscale fingerprint image and encode as ISO 19794-2:2005.
pub fn convert_gray_image_to_iso(gray: &GrayImage) -> Vec<u8> {
    let width = gray.width() as usize;
    let height = gray.height() as usize;

    let normalized = normalize(gray);
    let mask = segment_foreground(&normalized, width, height, 16);
    let orientation = estimate_orientation(&normalized, width, height, 8);
    let mut binary = adaptive_binarize(&normalized, &mask, width, height, 15);
    zhang_suen_thin(&mut binary, width, height);

    let minutiae = extract_minutiae(&binary, &mask, &orientation, width, height);
    encode_iso19794_2_2005(width as u16, height as u16, &minutiae)
}

/// Encode a list of minutiae into an ISO 19794-2:2005 binary template compatible with `TemplateIso19794_2_2005`.
pub fn encode_iso19794_2_2005(width: u16, height: u16, minutiae: &[Minutia]) -> Vec<u8> {
    let count = minutiae.len().min(MAXIMUM_MINUTIAE);
    // 8 (magic) + 16 (header) + 4 (fp header) + 6 * count + 2 (extension len)
    let total_length = (8 + 16 + 4 + count * 6 + 2) as u32;

    let mut out = Vec::with_capacity(total_length as usize);

    // 8-byte magic
    out.extend_from_slice(&MAGIC_VERSION);

    // 16-byte ISO record header
    out.extend_from_slice(&total_length.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes()); // rfu1
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&DEFAULT_PPCM.to_be_bytes()); // resolution X
    out.extend_from_slice(&DEFAULT_PPCM.to_be_bytes()); // resolution Y
    out.push(1u8); // fingerprint count
    out.push(0u8); // rfu2

    // 4-byte fingerprint header
    out.push(0u8); // finger position (unknown)
    out.push(0u8); // view / impression type
    out.push(80u8); // quality
    out.push(count as u8);

    // 6 bytes per minutia
    for m in minutiae.iter().take(count) {
        let m_type = (m.minutia_type as u16) & 0x03;
        let type_x = (m_type << 14) | (m.x & 0x3FFF);
        let rfu_y = m.y & 0x3FFF;

        // Inverse of TemplateIso19794_2_2005: a = 360 - angle_raw * (360 / 256)
        let deg = (m.angle % 360) as f32;
        let angle_raw = (((360.0 - deg) * (256.0 / 360.0)).round() as i32).rem_euclid(256) as u8;

        out.extend_from_slice(&type_x.to_be_bytes());
        out.extend_from_slice(&rfu_y.to_be_bytes());
        out.push(angle_raw);
        out.push(80u8); // minutia quality
    }

    // 2-byte extension data length (0)
    out.extend_from_slice(&0u16.to_be_bytes());

    out
}

/// Normalize pixel intensities to target mean/variance (0..255).
fn normalize(gray: &GrayImage) -> Vec<f32> {
    let pixels = gray.as_raw();
    let n = pixels.len().max(1) as f32;
    let mean = pixels.iter().map(|&p| p as f32).sum::<f32>() / n;
    let var = pixels
        .iter()
        .map(|&p| {
            let d = p as f32 - mean;
            d * d
        })
        .sum::<f32>()
        / n;
    let std_dev = var.sqrt().max(1.0);

    pixels
        .iter()
        .map(|&p| ((p as f32 - mean) / std_dev * 50.0 + 128.0).clamp(0.0, 255.0))
        .collect()
}

/// Block-wise variance segmentation to separate fingerprint ridges from flat background.
fn segment_foreground(img: &[f32], width: usize, height: usize, block: usize) -> Vec<bool> {
    let mut mask = vec![false; width * height];
    let mut block_vars = Vec::new();

    for by in (0..height).step_by(block) {
        for bx in (0..width).step_by(block) {
            let y_end = (by + block).min(height);
            let x_end = (bx + block).min(width);
            let mut sum = 0.0f32;
            let mut count = 0usize;
            for y in by..y_end {
                for x in bx..x_end {
                    sum += img[y * width + x];
                    count += 1;
                }
            }
            let mean = sum / count.max(1) as f32;
            let mut var = 0.0f32;
            for y in by..y_end {
                for x in bx..x_end {
                    let d = img[y * width + x] - mean;
                    var += d * d;
                }
            }
            var /= count.max(1) as f32;
            block_vars.push((bx, by, x_end, y_end, var));
        }
    }

    let max_var = block_vars
        .iter()
        .map(|b| b.4)
        .fold(0.0f32, f32::max);
    let threshold = max_var * 0.08;

    for (bx, by, x_end, y_end, var) in block_vars {
        if var >= threshold {
            for y in by..y_end {
                for x in bx..x_end {
                    mask[y * width + x] = true;
                }
            }
        }
    }

    mask
}

/// Estimate local ridge orientation (in radians) using Sobel gradients averaged per block.
fn estimate_orientation(img: &[f32], width: usize, height: usize, block: usize) -> Vec<f32> {
    let mut gx = vec![0.0f32; width * height];
    let mut gy = vec![0.0f32; width * height];

    for y in 1..height.saturating_sub(1) {
        for x in 1..width.saturating_sub(1) {
            let idx = y * width + x;
            let tl = img[(y - 1) * width + (x - 1)];
            let tc = img[(y - 1) * width + x];
            let tr = img[(y - 1) * width + (x + 1)];
            let ml = img[y * width + (x - 1)];
            let mr = img[y * width + (x + 1)];
            let bl = img[(y + 1) * width + (x - 1)];
            let bc = img[(y + 1) * width + x];
            let br = img[(y + 1) * width + (x + 1)];

            gx[idx] = -tl + tr - 2.0 * ml + 2.0 * mr - bl + br;
            gy[idx] = -tl - 2.0 * tc - tr + bl + 2.0 * bc + br;
        }
    }

    let mut orient = vec![0.0f32; width * height];
    for by in (0..height).step_by(block) {
        for bx in (0..width).step_by(block) {
            let y_end = (by + block).min(height);
            let x_end = (bx + block).min(width);
            let mut vx = 0.0f32;
            let mut vy = 0.0f32;
            for y in by..y_end {
                for x in bx..x_end {
                    let i = y * width + x;
                    vx += 2.0 * gx[i] * gy[i];
                    vy += gx[i] * gx[i] - gy[i] * gy[i];
                }
            }
            let theta = 0.5 * vx.atan2(vy) + std::f32::consts::FRAC_PI_2;
            for y in by..y_end {
                for x in bx..x_end {
                    orient[y * width + x] = theta;
                }
            }
        }
    }
    orient
}

/// Adaptive local thresholding: dark ridges become `1`, valleys/background become `0`.
fn adaptive_binarize(
    img: &[f32],
    mask: &[bool],
    width: usize,
    height: usize,
    window: usize,
) -> Vec<u8> {
    let mut integral = vec![0.0f64; (width + 1) * (height + 1)];
    for y in 0..height {
        let mut row_sum = 0.0f64;
        for x in 0..width {
            row_sum += img[y * width + x] as f64;
            integral[(y + 1) * (width + 1) + (x + 1)] =
                integral[y * (width + 1) + (x + 1)] + row_sum;
        }
    }

    let half = window / 2;
    let mut bin = vec![0u8; width * height];

    for y in 0..height {
        let y0 = y.saturating_sub(half);
        let y1 = (y + half + 1).min(height);
        for x in 0..width {
            let idx = y * width + x;
            if !mask[idx] {
                continue;
            }
            let x0 = x.saturating_sub(half);
            let x1 = (x + half + 1).min(width);
            let area = ((x1 - x0) * (y1 - y0)).max(1) as f64;
            let sum = integral[y1 * (width + 1) + x1]
                - integral[y0 * (width + 1) + x1]
                - integral[y1 * (width + 1) + x0]
                + integral[y0 * (width + 1) + x0];
            let local_mean = (sum / area) as f32;
            if img[idx] < local_mean - 4.0 {
                bin[idx] = 1;
            }
        }
    }
    bin
}

/// Zhang-Suen skeletonization algorithm to thin binary ridges to 1-pixel width.
fn zhang_suen_thin(bin: &mut [u8], width: usize, height: usize) {
    if width < 3 || height < 3 {
        return;
    }
    let mut to_remove = Vec::new();

    loop {
        let mut changed = false;

        for step in 0..2 {
            to_remove.clear();
            for y in 1..(height - 1) {
                for x in 1..(width - 1) {
                    let idx = y * width + x;
                    if bin[idx] == 0 {
                        continue;
                    }
                    let p2 = bin[(y - 1) * width + x];
                    let p3 = bin[(y - 1) * width + (x + 1)];
                    let p4 = bin[y * width + (x + 1)];
                    let p5 = bin[(y + 1) * width + (x + 1)];
                    let p6 = bin[(y + 1) * width + x];
                    let p7 = bin[(y + 1) * width + (x - 1)];
                    let p8 = bin[y * width + (x - 1)];
                    let p9 = bin[(y - 1) * width + (x - 1)];

                    let neighbors = p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9;
                    if !(2..=6).contains(&neighbors) {
                        continue;
                    }

                    let transitions = (p2 == 0 && p3 == 1) as u8
                        + (p3 == 0 && p4 == 1) as u8
                        + (p4 == 0 && p5 == 1) as u8
                        + (p5 == 0 && p6 == 1) as u8
                        + (p6 == 0 && p7 == 1) as u8
                        + (p7 == 0 && p8 == 1) as u8
                        + (p8 == 0 && p9 == 1) as u8
                        + (p9 == 0 && p2 == 1) as u8;
                    if transitions != 1 {
                        continue;
                    }

                    let cond = if step == 0 {
                        (p2 * p4 * p6 == 0) && (p4 * p6 * p8 == 0)
                    } else {
                        (p2 * p4 * p8 == 0) && (p2 * p6 * p8 == 0)
                    };

                    if cond {
                        to_remove.push(idx);
                    }
                }
            }

            if !to_remove.is_empty() {
                changed = true;
                for &idx in &to_remove {
                    bin[idx] = 0;
                }
            }
        }

        if !changed {
            break;
        }
    }
}

/// Extract ridge endings (CN=1) and bifurcations (CN=3) with border & distance filtering.
fn extract_minutiae(
    skel: &[u8],
    mask: &[bool],
    orient: &[f32],
    width: usize,
    height: usize,
) -> Vec<Minutia> {
    let margin = 12usize;
    let mut raw = Vec::new();

    if width <= margin * 2 || height <= margin * 2 {
        return raw;
    }

    for y in margin..(height - margin) {
        for x in margin..(width - margin) {
            let idx = y * width + x;
            if skel[idx] == 0 {
                continue;
            }

            // Skip minutiae too close to the foreground mask boundary
            if !mask[(y - 8) * width + x]
                || !mask[(y + 8) * width + x]
                || !mask[y * width + (x - 8)]
                || !mask[y * width + (x + 8)]
            {
                continue;
            }

            // 8-neighborhood clockwise
            let p = [
                skel[(y - 1) * width + x],
                skel[(y - 1) * width + (x + 1)],
                skel[y * width + (x + 1)],
                skel[(y + 1) * width + (x + 1)],
                skel[(y + 1) * width + x],
                skel[(y + 1) * width + (x - 1)],
                skel[y * width + (x - 1)],
                skel[(y - 1) * width + (x - 1)],
            ];

            let mut cn = 0u8;
            for i in 0..8 {
                cn += p[i].abs_diff(p[(i + 1) % 8]);
            }
            cn /= 2;

            let m_type = match cn {
                1 => MinutiaType::RidgeEnding,
                3 => MinutiaType::RidgeBifurcation,
                _ => continue,
            };

            let deg = orient[idx].to_degrees().rem_euclid(360.0).round() as u16 % 360;
            raw.push(Minutia::new(m_type, x as u16, y as u16, deg));
        }
    }

    // Filter out spurious minutiae that are too close to each other
    const MIN_DIST_SQ: i32 = 10 * 10;
    let mut filtered: Vec<Minutia> = Vec::new();
    for m in raw {
        let too_close = filtered.iter().any(|existing| {
            let dx = existing.x as i32 - m.x as i32;
            let dy = existing.y as i32 - m.y as i32;
            dx * dx + dy * dy < MIN_DIST_SQ
        });
        if !too_close {
            filtered.push(m);
            if filtered.len() >= MAXIMUM_MINUTIAE {
                break;
            }
        }
    }

    filtered
}
