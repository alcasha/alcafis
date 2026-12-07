use crate::field::Dimensions;
use crate::fingerprint::FingerprintTrait;
use crate::minutia::{Minutia, MinutiaType};
use crate::template::{Template, MAXIMUM_FINGERPRINTS, MAXIMUM_MINUTIAE};
use std::fs;
use std::path::Path;

pub const MAGIC_VERSION: [u8; 8] = [b'F', b'M', b'R', 0, b' ', b'2', b'0', 0];
pub const HEADER_SIZE: usize = 16;
pub const FINGERPRINT_HEADER_SIZE: usize = 4;
pub const MINUTIA_SIZE: usize = 6;
pub const MINIMUM_LENGTH: usize = MAGIC_VERSION.len() + HEADER_SIZE;
pub const MAXIMUM_LENGTH: usize = MINIMUM_LENGTH
    + MAXIMUM_FINGERPRINTS * (FINGERPRINT_HEADER_SIZE + MAXIMUM_MINUTIAE * MINUTIA_SIZE);

#[derive(Debug, Clone)]
pub struct TemplateIso19794_2_2005<I, F: FingerprintTrait> {
    id: I,
    fps: Vec<F>,
}

impl<I, F: FingerprintTrait> TemplateIso19794_2_2005<I, F> {
    pub fn new(id: I) -> Self {
        Self {
            id,
            fps: Vec::new(),
        }
    }

    pub fn load_file<P: AsRef<Path>>(&mut self, path: P) -> bool {
        match fs::read(path) {
            Ok(data) => self.load_bytes(&data),
            Err(e) => {
                eprintln!("TemplateIso19794_2_2005::load_file: unable to open: {e}");
                false
            }
        }
    }

    pub fn load_bytes(&mut self, data: &[u8]) -> bool {
        if data.len() < MINIMUM_LENGTH || data.len() > MAXIMUM_LENGTH {
            return false;
        }
        if &data[0..8] != &MAGIC_VERSION {
            return false;
        }

        let mut pos = 8;
        let total_length =
            u32::from_be_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
        pos += 4;
        if total_length != data.len() {
            return false;
        }

        let _rfu1 = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let width = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let height = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let _res_x = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let _res_y = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let fingerprint_count = data[pos] as usize;
        pos += 1;
        let _rfu2 = data[pos];
        pos += 1;

        let mut fps = Vec::with_capacity(fingerprint_count);

        for _ in 0..fingerprint_count {
            if pos + FINGERPRINT_HEADER_SIZE > data.len() {
                return false;
            }
            let _position = data[pos];
            let _rfu = data[pos + 1];
            let _quality = data[pos + 2];
            let minutia_count = data[pos + 3] as usize;
            pos += FINGERPRINT_HEADER_SIZE;

            let keep_count = minutia_count.min(MAXIMUM_MINUTIAE);
            let mut minutiae = Vec::with_capacity(keep_count);

            for m in 0..minutia_count {
                if pos + MINUTIA_SIZE > data.len() {
                    return false;
                }
                let type_x = u16::from_be_bytes([data[pos], data[pos + 1]]);
                let rfu_y = u16::from_be_bytes([data[pos + 2], data[pos + 3]]);
                let angle_raw = data[pos + 4];
                let _quality = data[pos + 5];
                pos += MINUTIA_SIZE;

                if m < keep_count {
                    let m_type = ((type_x >> 14) & 0x03) as u8;
                    let x = type_x & 0x3FFF;
                    let y = rfu_y & 0x3FFF;

                    let a = (360.0f32 - (angle_raw as f32) * (360.0f32 / 256.0f32)) as u16;
                    let adjusted_angle = if a > 360 { a - 360 } else { a };

                    minutiae.push(Minutia::new(
                        MinutiaType::from(m_type),
                        x,
                        y,
                        adjusted_angle,
                    ));
                }
            }

            if pos + 2 > data.len() {
                return false;
            }
            let extension_len = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
            pos += 2;
            if pos + extension_len > data.len() {
                return false;
            }
            pos += extension_len;

            fps.push(minutiae);
        }

        let dimensions: Dimensions = (width, height);
        self.load_minutiae(dimensions, fps)
    }
}

impl<I, F: FingerprintTrait> Template<I, F> for TemplateIso19794_2_2005<I, F> {
    fn id(&self) -> &I {
        &self.id
    }

    fn fingerprints(&self) -> &[F] {
        &self.fps
    }

    fn fingerprints_mut(&mut self) -> &mut Vec<F> {
        &mut self.fps
    }
}
