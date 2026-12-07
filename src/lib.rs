pub mod fast_math;
pub mod field;
pub mod fingerprint;
pub mod image_to_iso;
#[cfg(feature = "jni")]
pub mod jni_bridge;
pub mod match_many;
pub mod matcher;
pub mod minutia;
pub mod param;
pub mod render;
pub mod template;
pub mod template_ansi378_2004;
pub mod template_csv;
pub mod template_format;
pub mod template_iso19794_2_2005;
pub mod triplet;

use crate::fingerprint::Fingerprint;
use crate::image_to_iso::convert_image_bytes_to_iso;
use crate::match_many::MatchMany;
use crate::matcher::MatchSimilarity;
use crate::render::Render;
use crate::template::Template;
use crate::template_iso19794_2_2005::TemplateIso19794_2_2005;
use std::ffi::{c_char, c_double, c_int, CString};
use std::panic::catch_unwind;
use std::slice;

type MyTemplate = TemplateIso19794_2_2005<u32, Fingerprint>;

/// Performs a 1:1 (One-to-One) fingerprint match between a probe template
/// and a single candidate template.
///
/// # Safety
/// `probe` and `candidate` must be valid, non-null pointers to at least
/// `probe_len` and `cand_len` readable bytes respectively.
#[export_name = "match"]
pub unsafe extern "C" fn c_match(
    probe: *const u8,
    probe_len: c_int,
    candidate: *const u8,
    cand_len: c_int,
) -> c_double {
    catch_unwind(|| {
        if probe.is_null() || candidate.is_null() || probe_len <= 0 || cand_len <= 0 {
            return -1.0;
        }
        let probe_slice = slice::from_raw_parts(probe, probe_len as usize);
        let cand_slice = slice::from_raw_parts(candidate, cand_len as usize);

        let mut t1 = MyTemplate::new(1);
        let mut t2 = MyTemplate::new(2);

        if !t1.load_bytes(probe_slice) || !t2.load_bytes(cand_slice) {
            return -1.0;
        }

        if t1.fingerprints().is_empty() || t2.fingerprints().is_empty() {
            return 0.0;
        }

        let mut matcher = MatchSimilarity::new();
        let score = matcher.compute_similarity(&t1.fingerprints()[0], &t2.fingerprints()[0]);
        score as c_double
    })
    .unwrap_or(-1.0)
}

/// Performs a 1:N (One-to-Many) fingerprint match against a database of candidates.
///
/// # Safety
/// `probe_data` must point to `probe_len` readable bytes. `db_data` and `db_lens`
/// must point to arrays of length `db_count`, where each non-null `db_data[i]`
/// points to `db_lens[i]` readable bytes. If non-null, `result_score` must be
/// valid for a 1-byte write.
#[no_mangle]
pub unsafe extern "C" fn match_one_many(
    probe_data: *const u8,
    probe_len: c_int,
    db_data: *const *const u8,
    db_lens: *const c_int,
    db_count: c_int,
    result_score: *mut u8,
) -> c_int {
    catch_unwind(|| {
        if probe_data.is_null()
            || probe_len <= 0
            || db_data.is_null()
            || db_lens.is_null()
            || db_count <= 0
        {
            return -1;
        }

        let probe_slice = slice::from_raw_parts(probe_data, probe_len as usize);
        let mut probe_template = MyTemplate::new(0);
        if !probe_template.load_bytes(probe_slice) {
            return -1;
        }

        let count = db_count as usize;
        let ptrs = slice::from_raw_parts(db_data, count);
        let lens = slice::from_raw_parts(db_lens, count);

        let mut candidates = Vec::with_capacity(count);
        for i in 0..count {
            let ptr = ptrs[i];
            let len = lens[i];
            if !ptr.is_null() && len > 0 {
                let bytes = slice::from_raw_parts(ptr, len as usize);
                let mut temp = MyTemplate::new(i as u32);
                if temp.load_bytes(bytes) {
                    candidates.push(temp);
                }
            }
        }

        let matcher = MatchMany::<MyTemplate>::new();
        let (best_score, best_candidate) = matcher.one_many(&probe_template, &candidates);

        if !result_score.is_null() {
            *result_score = best_score;
        }

        match best_candidate {
            Some(cand) => *cand.id() as c_int,
            None => -1,
        }
    })
    .unwrap_or(-1)
}

/// Performs an N:N (Many-to-Many) fingerprint match, calculating scores
/// for all templates against each other.
///
/// # Safety
/// `db_data` and `db_lens` must point to arrays of length `db_count`, where each
/// non-null `db_data[i]` points to `db_lens[i]` readable bytes. `out_scores` must
/// be valid for writing `N * N` bytes, where `N` is the number of valid templates.
#[no_mangle]
pub unsafe extern "C" fn match_many_many(
    out_scores: *mut u8,
    db_data: *const *const u8,
    db_lens: *const c_int,
    db_count: c_int,
) {
    let _ = catch_unwind(|| {
        if out_scores.is_null() || db_data.is_null() || db_lens.is_null() || db_count <= 0 {
            return;
        }

        let count = db_count as usize;
        let ptrs = slice::from_raw_parts(db_data, count);
        let lens = slice::from_raw_parts(db_lens, count);

        let mut templates = Vec::with_capacity(count);
        for i in 0..count {
            let ptr = ptrs[i];
            let len = lens[i];
            if !ptr.is_null() && len > 0 {
                let bytes = slice::from_raw_parts(ptr, len as usize);
                let mut temp = MyTemplate::new(i as u32);
                if temp.load_bytes(bytes) {
                    templates.push(temp);
                }
            }
        }

        let loaded_count = templates.len();
        let mut scores = vec![0u8; loaded_count * loaded_count];

        let matcher = MatchMany::<MyTemplate>::new();
        matcher.many_many(&mut scores, &templates);

        let out_slice = slice::from_raw_parts_mut(out_scores, scores.len());
        out_slice.copy_from_slice(&scores);
    });
}

/// Converts raw JPG/PNG image bytes into an ISO 19794-2:2005 template.
/// Returns a heap-allocated byte buffer (free with `alcafis_free_bytes`) and writes its length to `out_len`.
///
/// # Safety
/// `img_data` must point to `img_len` readable bytes, and `out_len` must be a
/// valid, non-null pointer for writing a `c_int`.
#[no_mangle]
pub unsafe extern "C" fn image_to_iso(
    img_data: *const u8,
    img_len: c_int,
    out_len: *mut c_int,
) -> *mut u8 {
    catch_unwind(|| {
        if img_data.is_null() || img_len <= 0 || out_len.is_null() {
            return std::ptr::null_mut();
        }
        let img_slice = slice::from_raw_parts(img_data, img_len as usize);
        match convert_image_bytes_to_iso(img_slice) {
            Ok(mut iso) => {
                iso.shrink_to_fit();
                let len = iso.len() as c_int;
                let ptr = iso.as_mut_ptr();
                std::mem::forget(iso);
                *out_len = len;
                ptr
            }
            Err(_) => std::ptr::null_mut(),
        }
    })
    .unwrap_or(std::ptr::null_mut())
}

/// Renders minutiae of an ISO template as a null-terminated SVG string.
/// Free the returned pointer with `alcafis_free_string`.
///
/// # Safety
/// `iso_data` must point to `iso_len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn render_minutiae_svg(iso_data: *const u8, iso_len: c_int) -> *mut c_char {
    catch_unwind(|| {
        if iso_data.is_null() || iso_len <= 0 {
            return std::ptr::null_mut();
        }
        let slice = slice::from_raw_parts(iso_data, iso_len as usize);
        match Render::minutiae_from_iso(slice)
            .and_then(|s| CString::new(s).map_err(|e| e.to_string()))
        {
            Ok(cstr) => cstr.into_raw(),
            Err(_) => std::ptr::null_mut(),
        }
    })
    .unwrap_or(std::ptr::null_mut())
}

/// Renders matched minutiae pairs between two ISO templates into `out_svg1` and `out_svg2`.
/// Returns 0 on success, -1 on error. Free both strings with `alcafis_free_string`.
///
/// # Safety
/// `probe_data` and `cand_data` must point to `probe_len` and `cand_len` readable
/// bytes respectively. `out_svg1` and `out_svg2` must be valid, non-null pointers
/// for writing `*mut c_char`.
#[no_mangle]
pub unsafe extern "C" fn render_pairs_svg(
    probe_data: *const u8,
    probe_len: c_int,
    cand_data: *const u8,
    cand_len: c_int,
    out_svg1: *mut *mut c_char,
    out_svg2: *mut *mut c_char,
) -> c_int {
    catch_unwind(|| {
        if probe_data.is_null()
            || probe_len <= 0
            || cand_data.is_null()
            || cand_len <= 0
            || out_svg1.is_null()
            || out_svg2.is_null()
        {
            return -1;
        }
        let p_slice = slice::from_raw_parts(probe_data, probe_len as usize);
        let c_slice = slice::from_raw_parts(cand_data, cand_len as usize);
        match Render::pairs_from_iso(p_slice, c_slice) {
            Ok((s1, s2)) => {
                if let (Ok(c1), Ok(c2)) = (CString::new(s1), CString::new(s2)) {
                    *out_svg1 = c1.into_raw();
                    *out_svg2 = c2.into_raw();
                    0
                } else {
                    -1
                }
            }
            Err(_) => -1,
        }
    })
    .unwrap_or(-1)
}

/// Renders both minutiae and matched pairs between two ISO templates into `out_svg1` and `out_svg2`.
/// Returns 0 on success, -1 on error. Free both strings with `alcafis_free_string`.
///
/// # Safety
/// `probe_data` and `cand_data` must point to `probe_len` and `cand_len` readable
/// bytes respectively. `out_svg1` and `out_svg2` must be valid, non-null pointers
/// for writing `*mut c_char`.
#[no_mangle]
pub unsafe extern "C" fn render_all_svg(
    probe_data: *const u8,
    probe_len: c_int,
    cand_data: *const u8,
    cand_len: c_int,
    out_svg1: *mut *mut c_char,
    out_svg2: *mut *mut c_char,
) -> c_int {
    catch_unwind(|| {
        if probe_data.is_null()
            || probe_len <= 0
            || cand_data.is_null()
            || cand_len <= 0
            || out_svg1.is_null()
            || out_svg2.is_null()
        {
            return -1;
        }
        let p_slice = slice::from_raw_parts(probe_data, probe_len as usize);
        let c_slice = slice::from_raw_parts(cand_data, cand_len as usize);
        match Render::all_from_iso(p_slice, c_slice) {
            Ok((s1, s2)) => {
                if let (Ok(c1), Ok(c2)) = (CString::new(s1), CString::new(s2)) {
                    *out_svg1 = c1.into_raw();
                    *out_svg2 = c2.into_raw();
                    0
                } else {
                    -1
                }
            }
            Err(_) => -1,
        }
    })
    .unwrap_or(-1)
}

/// Frees a byte buffer returned by `image_to_iso`.
///
/// # Safety
/// `ptr` and `len` must have been returned by `image_to_iso`, and `ptr` must not
/// have already been freed.
#[no_mangle]
pub unsafe extern "C" fn alcafis_free_bytes(ptr: *mut u8, len: c_int) {
    if !ptr.is_null() && len > 0 {
        let _ = Vec::from_raw_parts(ptr, len as usize, len as usize);
    }
}

/// Frees a string returned by `render_*_svg`.
///
/// # Safety
/// `ptr` must be a valid pointer returned by `render_minutiae_svg`,
/// `render_pairs_svg`, or `render_all_svg`, and must not have already been freed.
#[no_mangle]
pub unsafe extern "C" fn alcafis_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = CString::from_raw(ptr);
    }
}
