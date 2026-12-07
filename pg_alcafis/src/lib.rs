use alcafis::fingerprint::Fingerprint;
use alcafis::image_to_iso::convert_image_bytes_to_iso;
use alcafis::matcher::MatchSimilarity;
use alcafis::render::Render;
use alcafis::template::Template;
use alcafis::template_format::{convert_ansi_to_iso, identify, TemplateFormat};
use alcafis::template_iso19794_2_2005::TemplateIso19794_2_2005;
use pgrx::prelude::*;

::pgrx::pg_module_magic!();

type MyTemplate = TemplateIso19794_2_2005<u32, Fingerprint>;

/// 1:1 fingerprint similarity score between two ISO 19794-2:2005 templates (`bytea`).
/// Returns similarity score (0.0..255.0), or -1.0 if either template is invalid.
#[pg_extern(immutable, parallel_safe)]
fn alcafis_match(probe: &[u8], candidate: &[u8]) -> f64 {
    if probe.is_empty() || candidate.is_empty() {
        return -1.0;
    }

    let mut t1 = MyTemplate::new(1);
    let mut t2 = MyTemplate::new(2);
    if !t1.load_bytes(probe) || !t2.load_bytes(candidate) {
        return -1.0;
    }
    if t1.fingerprints().is_empty() || t2.fingerprints().is_empty() {
        return 0.0;
    }

    let mut matcher = MatchSimilarity::new();
    matcher.compute_similarity(&t1.fingerprints()[0], &t2.fingerprints()[0]) as f64
}

/// Convert raw JPG/PNG image bytes (`bytea`) into an ISO 19794-2:2005 binary template (`bytea`).
#[pg_extern(immutable, parallel_safe)]
fn alcafis_image_to_iso(img_bytes: &[u8]) -> Vec<u8> {
    convert_image_bytes_to_iso(img_bytes).unwrap_or_else(|e| error!("alcafis_image_to_iso: {e}"))
}

/// Identify template format (`ISO_19794_2_2005`, `ANSI_378_2004`, or `UNKNOWN`).
#[pg_extern(immutable, parallel_safe)]
fn alcafis_identify_format(data: &[u8]) -> &'static str {
    match identify(data) {
        TemplateFormat::Iso19794_2_2005 => "ISO_19794_2_2005",
        TemplateFormat::Ansi378_2004 => "ANSI_378_2004",
        TemplateFormat::Unknown => "UNKNOWN",
    }
}

/// Convert an ANSI 378-2004 template (`bytea`) to ISO 19794-2:2005 (`bytea`).
#[pg_extern(immutable, parallel_safe)]
fn alcafis_ansi_to_iso(ansi_bytes: &[u8]) -> Vec<u8> {
    convert_ansi_to_iso(ansi_bytes).unwrap_or_else(|e| error!("alcafis_ansi_to_iso: {e}"))
}

/// Render minutiae of an ISO 19794-2:2005 template as an SVG string (`text`).
#[pg_extern(immutable, parallel_safe)]
fn alcafis_render_minutiae(iso_bytes: &[u8]) -> String {
    Render::minutiae_from_iso(iso_bytes).unwrap_or_else(|e| error!("alcafis_render_minutiae: {e}"))
}

/// Render matched minutiae pairs between two ISO templates as a table row `(probe_svg, candidate_svg)`.
#[pg_extern(immutable, parallel_safe)]
fn alcafis_render_pairs(
    probe_iso: &[u8],
    candidate_iso: &[u8],
) -> TableIterator<'static, (name!(probe_svg, String), name!(candidate_svg, String))> {
    let (svg1, svg2) = Render::pairs_from_iso(probe_iso, candidate_iso)
        .unwrap_or_else(|e| error!("alcafis_render_pairs: {e}"));
    TableIterator::once((svg1, svg2))
}

/// Render both minutiae and matched pairs between two ISO templates as `(probe_svg, candidate_svg)`.
#[pg_extern(immutable, parallel_safe)]
fn alcafis_render_all(
    probe_iso: &[u8],
    candidate_iso: &[u8],
) -> TableIterator<'static, (name!(probe_svg, String), name!(candidate_svg, String))> {
    let (svg1, svg2) = Render::all_from_iso(probe_iso, candidate_iso)
        .unwrap_or_else(|e| error!("alcafis_render_all: {e}"));
    TableIterator::once((svg1, svg2))
}

#[cfg(any(test, feature = "pg_test"))]
#[pg_schema]
mod tests {
    use pgrx::prelude::*;

    #[pg_test]
    fn test_invalid_template_returns_minus_one() {
        assert_eq!(crate::alcafis_match(&[], &[]), -1.0);
    }

    #[pg_test]
    fn test_identify_unknown_format() {
        assert_eq!(crate::alcafis_identify_format(b"INVALID"), "UNKNOWN");
    }
}

#[cfg(test)]
pub mod pg_test {
    pub fn setup(_options: Vec<&str>) {}

    #[must_use]
    pub fn postgresql_conf_options() -> Vec<&'static str> {
        vec![]
    }
}
