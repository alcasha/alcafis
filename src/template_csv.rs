use crate::fingerprint::FingerprintTrait;
use crate::minutia::{Minutia, MinutiaType};
use crate::template::Template;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct TemplateCsv<I, F: FingerprintTrait> {
    id: I,
    fps: Vec<F>,
}

impl<I, F: FingerprintTrait> TemplateCsv<I, F> {
    pub fn new(id: I) -> Self {
        Self {
            id,
            fps: Vec::new(),
        }
    }

    pub fn load_file<P: AsRef<Path>>(&mut self, path: P) -> bool {
        let Ok(content) = fs::read_to_string(path) else {
            return false;
        };
        let mut lines = content.lines();
        let Some(first) = lines.next() else {
            return false;
        };

        let mut dims = first.split(',');
        let width: u16 = dims.next().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        let height: u16 = dims.next().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        if width == 0 || height == 0 {
            return false;
        }

        let mut minutiae = Vec::new();
        for line in lines {
            if line.trim().is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if parts.len() < 4 {
                continue;
            }
            let m_type: u8 = parts[0].parse().unwrap_or(0);
            let x: u16 = parts[1].parse().unwrap_or(0);
            let y: u16 = parts[2].parse().unwrap_or(0);
            let angle_rad: f32 = parts[3].parse().unwrap_or(0.0);

            if m_type == 0 {
                return false;
            }
            let deg = angle_rad.to_degrees().round() as u16;
            minutiae.push(Minutia::new(MinutiaType::from(m_type), x, y, deg));
        }

        self.load_minutiae((width, height), vec![minutiae])
    }
}

impl<I, F: FingerprintTrait> Template<I, F> for TemplateCsv<I, F> {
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
