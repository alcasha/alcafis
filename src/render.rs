use crate::fast_math::FastMath;
use crate::field::Dimensions;
use crate::fingerprint::FingerprintRenderable;
use crate::matcher::Match;
use crate::minutia::MinutiaType;
use crate::template::Template;
use crate::template_iso19794_2_2005::TemplateIso19794_2_2005;

pub struct Render;

impl Render {
    /// Render all minutiae of a fingerprint as an SVG string.
    pub fn minutiae(fp: &FingerprintRenderable) -> String {
        let mut svg = String::with_capacity(1024);
        Self::open(&mut svg, fp.dimensions());
        Self::add_minutiae(&mut svg, fp);
        Self::close(&mut svg);
        svg
    }

    /// Render only matched minutiae pairs between two fingerprints as a pair of SVG strings.
    pub fn pairs(
        fp1: &FingerprintRenderable,
        fp2: &FingerprintRenderable,
    ) -> Result<(String, String), String> {
        let mut svg1 = String::with_capacity(1024);
        let mut svg2 = String::with_capacity(1024);
        Self::open(&mut svg1, fp1.dimensions());
        Self::open(&mut svg2, fp2.dimensions());
        Self::add_pairs(&mut svg1, &mut svg2, fp1, fp2)?;
        Self::close(&mut svg1);
        Self::close(&mut svg2);
        Ok((svg1, svg2))
    }

    /// Render both minutiae and matched pairs for two fingerprints as a pair of SVG strings.
    pub fn all(
        fp1: &FingerprintRenderable,
        fp2: &FingerprintRenderable,
    ) -> Result<(String, String), String> {
        let mut svg1 = String::with_capacity(2048);
        let mut svg2 = String::with_capacity(2048);
        Self::open(&mut svg1, fp1.dimensions());
        Self::open(&mut svg2, fp2.dimensions());
        Self::add_minutiae(&mut svg1, fp1);
        Self::add_minutiae(&mut svg2, fp2);
        Self::add_pairs(&mut svg1, &mut svg2, fp1, fp2)?;
        Self::close(&mut svg1);
        Self::close(&mut svg2);
        Ok((svg1, svg2))
    }

    /// Convenience: load ISO 19794-2:2005 bytes and render minutiae SVG.
    pub fn minutiae_from_iso(iso_bytes: &[u8]) -> Result<String, String> {
        let mut t = TemplateIso19794_2_2005::<u32, FingerprintRenderable>::new(1);
        if !t.load_bytes(iso_bytes) || t.fingerprints().is_empty() {
            return Err("Failed to load ISO template".to_string());
        }
        Ok(Self::minutiae(&t.fingerprints()[0]))
    }

    /// Convenience: load two ISO 19794-2:2005 templates and render matched pairs SVGs.
    pub fn pairs_from_iso(
        probe_iso: &[u8],
        cand_iso: &[u8],
    ) -> Result<(String, String), String> {
        let mut t1 = TemplateIso19794_2_2005::<u32, FingerprintRenderable>::new(1);
        let mut t2 = TemplateIso19794_2_2005::<u32, FingerprintRenderable>::new(2);
        if !t1.load_bytes(probe_iso) || t1.fingerprints().is_empty() {
            return Err("Failed to load probe ISO template".to_string());
        }
        if !t2.load_bytes(cand_iso) || t2.fingerprints().is_empty() {
            return Err("Failed to load candidate ISO template".to_string());
        }
        Self::pairs(&t1.fingerprints()[0], &t2.fingerprints()[0])
    }

    /// Convenience: load two ISO 19794-2:2005 templates and render both minutiae and matched pairs SVGs.
    pub fn all_from_iso(
        probe_iso: &[u8],
        cand_iso: &[u8],
    ) -> Result<(String, String), String> {
        let mut t1 = TemplateIso19794_2_2005::<u32, FingerprintRenderable>::new(1);
        let mut t2 = TemplateIso19794_2_2005::<u32, FingerprintRenderable>::new(2);
        if !t1.load_bytes(probe_iso) || t1.fingerprints().is_empty() {
            return Err("Failed to load probe ISO template".to_string());
        }
        if !t2.load_bytes(cand_iso) || t2.fingerprints().is_empty() {
            return Err("Failed to load candidate ISO template".to_string());
        }
        Self::all(&t1.fingerprints()[0], &t2.fingerprints()[0])
    }

    fn add_minutiae(svg: &mut String, fp: &FingerprintRenderable) {
        const LINE_LENGTH: f32 = 10.0;
        for m in fp.minutiae() {
            let r = FastMath::degrees_to_radians(m.angle) as i16;
            let x1 = m.x as i32;
            let y1 = m.y as i32;
            let x2 = x1 + (LINE_LENGTH * FastMath::cos(r)) as i32;
            let y2 = y1 + (LINE_LENGTH * FastMath::sin(r)) as i32;
            svg.push_str(&format!(
                r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"/>"#
            ));

            if m.minutia_type == MinutiaType::RidgeBifurcation {
                svg.push_str(&format!(
                    r#"<rect x="{}" y="{}" width="8" height="8"/>"#,
                    x1 - 2,
                    y1 - 2
                ));
            } else {
                svg.push_str(&format!(r#"<circle cx="{x1}" cy="{y1}" r="4"/>"#));
            }
        }
    }

    fn add_pairs(
        svg1: &mut String,
        svg2: &mut String,
        fp1: &FingerprintRenderable,
        fp2: &FingerprintRenderable,
    ) -> Result<(), String> {
        if fp1.dimensions() != fp2.dimensions() {
            return Err("Mismatched fingerprint dimensions not supported for pair rendering".to_string());
        }
        let scale_x = (fp1.dimensions().0 as f32) / 256.0;
        let scale_y = (fp1.dimensions().1 as f32) / 256.0;

        let mut matcher = Match::new();
        let pairs = matcher.compute_renderable(fp1, fp2);

        for p in pairs {
            let x1 = ((p.probe.x() as f32) * scale_x).round() as i32;
            let y1 = ((p.probe.y() as f32) * scale_y).round() as i32;
            svg1.push_str(&format!(
                r##"<circle cx="{x1}" cy="{y1}" r="8" stroke="#0000ff" stroke-width="2" fill="none"/>"##
            ));
            svg1.push_str(&format!(
                r##"<text x="{}" y="{}" stroke="#0000ff" class="small">{}</text>"##,
                x1 + 9,
                y1 + 2,
                p.similarity
            ));

            let x2 = ((p.candidate.x() as f32) * scale_x).round() as i32;
            let y2 = ((p.candidate.y() as f32) * scale_y).round() as i32;
            svg2.push_str(&format!(
                r##"<circle cx="{x2}" cy="{y2}" r="8" stroke="#0000ff" stroke-width="2" fill="none"/>"##
            ));
            svg2.push_str(&format!(
                r##"<text x="{}" y="{}" stroke="#0000ff" class="small">{}</text>"##,
                x2 + 9,
                y2 + 2,
                p.similarity
            ));
        }

        Ok(())
    }

    fn open(svg: &mut String, dimensions: Dimensions) {
        svg.push_str(&format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" stroke="#545454" fill="#121212">"##,
            dimensions.0, dimensions.1
        ));
        svg.push_str(
            r#"
    <style>
        .small { font-size: 8px; font-family: monospace; }
    </style>
    "#,
        );
    }

    fn close(svg: &mut String) {
        svg.push_str("</svg>");
    }
}
