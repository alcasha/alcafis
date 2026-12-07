use crate::field::Dimensions;
use crate::fingerprint::FingerprintTrait;
use crate::minutia::{Minutia, MinutiaType};
use crate::template::{Template, MAXIMUM_FINGERPRINTS, MAXIMUM_MINUTIAE};
use std::fs;
use std::path::Path;

pub const MAGIC_VERSION: [u8; 8] = [b'F', b'M', b'R', 0, b' ', b'2', b'0', 0];
pub const MINIMUM_LENGTH: usize = 26;
pub const MAXIMUM_LENGTH: usize =
    MINIMUM_LENGTH + MAXIMUM_FINGERPRINTS * (4 + MAXIMUM_MINUTIAE * 6);

#[derive(Debug, Clone)]
pub struct TemplateAnsi378_2004<I, F: FingerprintTrait> {
    id: I,
    fps: Vec<F>,
}

impl<I, F: FingerprintTrait> TemplateAnsi378_2004<I, F> {
    pub fn new(id: I) -> Self {
        Self {
            id,
            fps: Vec::new(),
        }
    }

    pub fn load_file<P: AsRef<Path>>(&mut self, path: P) -> bool {
        match fs::read(path) {
            Ok(data) => {
                if data.len() < MINIMUM_LENGTH || data.len() > MAXIMUM_LENGTH {
                    return false;
                }
                self.load_bytes(&data)
            }
            Err(_) => false,
        }
    }

    pub fn load_bytes(&mut self, data: &[u8]) -> bool {
        if data.len() < MINIMUM_LENGTH || &data[0..8] != &MAGIC_VERSION {
            return false;
        }

        let mut pos = 8;
        let mut _total_length = u16::from_be_bytes([data[pos], data[pos + 1]]) as u32;
        pos += 2;

        if _total_length == 0 {
            if pos + 4 > data.len() {
                return false;
            }
            let hi = u16::from_be_bytes([data[pos], data[pos + 1]]) as u32;
            let lo = u16::from_be_bytes([data[pos + 2], data[pos + 3]]) as u32;
            _total_length = (hi << 16) | lo;
            pos += 4;
        }

        if pos + 16 > data.len() {
            return false;
        }

        let _vendor_id = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let _subformat = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let _sensor_id = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;

        let width = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let height = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let _res_x = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let _res_y = u16::from_be_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let count = data[pos] as usize;
        pos += 2; // count + 1 reserved byte

        let mut fps = Vec::with_capacity(count);
        for _ in 0..count {
            if pos + 4 > data.len() {
                return false;
            }
            let _position = data[pos];
            let _offset_type = data[pos + 1];
            let _quality = data[pos + 2];
            let minutia_count = data[pos + 3] as usize;
            pos += 4;

            let keep = minutia_count.min(MAXIMUM_MINUTIAE);
            let mut minutiae = Vec::with_capacity(keep);

            for m in 0..minutia_count {
                if pos + 6 > data.len() {
                    return false;
                }
                let type_x = u16::from_be_bytes([data[pos], data[pos + 1]]);
                let pos_y = u16::from_be_bytes([data[pos + 2], data[pos + 3]]);
                let angle_raw = data[pos + 4];
                let _quality = data[pos + 5];
                pos += 6;

                if m < keep {
                    let m_type = ((type_x >> 14) & 0x03) as u8;
                    let x = type_x & 0x3FFF;
                    let y = pos_y & 0x3FFF;
                    let a = (360.0f32 - (angle_raw as f32) * (360.0f32 / 256.0f32)) as u16;
                    let adjusted = if a > 360 { a - 360 } else { a };

                    minutiae.push(Minutia::new(MinutiaType::from(m_type), x, y, adjusted));
                }
            }
            fps.push(minutiae);
        }

        let dimensions: Dimensions = (width, height);
        self.load_minutiae(dimensions, fps)
    }
}

impl<I, F: FingerprintTrait> Template<I, F> for TemplateAnsi378_2004<I, F> {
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
