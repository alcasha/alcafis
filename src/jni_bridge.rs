use crate::fingerprint::Fingerprint;
use crate::image_to_iso::convert_image_bytes_to_iso;
use crate::match_many::MatchMany;
use crate::matcher::MatchSimilarity;
use crate::render::Render;
use crate::template::Template;
use crate::template_iso19794_2_2005::TemplateIso19794_2_2005;
use jni::objects::{JByteArray, JClass, JObjectArray};
use jni::sys::{jbyteArray, jdouble, jint, jobjectArray, jstring};
use jni::JNIEnv;
use std::panic::{catch_unwind, AssertUnwindSafe};

type MyTemplate = TemplateIso19794_2_2005<u32, Fingerprint>;

/// Java: `public static native double match(byte[] probe, byte[] candidate);`
#[no_mangle]
pub extern "system" fn Java_io_github_alcasha_alcafis_Alcafis_match<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
    probe: JByteArray<'local>,
    candidate: JByteArray<'local>,
) -> jdouble {
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(probe_bytes) = env.convert_byte_array(probe) else {
            return -1.0;
        };
        let Ok(cand_bytes) = env.convert_byte_array(candidate) else {
            return -1.0;
        };

        let mut t1 = MyTemplate::new(1);
        let mut t2 = MyTemplate::new(2);
        if !t1.load_bytes(&probe_bytes) || !t2.load_bytes(&cand_bytes) {
            return -1.0;
        }
        if t1.fingerprints().is_empty() || t2.fingerprints().is_empty() {
            return 0.0;
        }

        let mut matcher = MatchSimilarity::new();
        matcher.compute_similarity(&t1.fingerprints()[0], &t2.fingerprints()[0]) as jdouble
    }))
    .unwrap_or(-1.0)
}

/// Java: `public static native int matchOneMany(byte[] probe, byte[][] db, byte[] resultScore);`
#[no_mangle]
pub extern "system" fn Java_io_github_alcasha_alcafis_Alcafis_matchOneMany<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    probe: JByteArray<'local>,
    db: JObjectArray<'local>,
    result_score: JByteArray<'local>,
) -> jint {
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(probe_bytes) = env.convert_byte_array(probe) else {
            return -1;
        };
        let mut probe_template = MyTemplate::new(0);
        if !probe_template.load_bytes(&probe_bytes) {
            return -1;
        }

        let Ok(db_len) = env.get_array_length(&db) else {
            return -1;
        };
        if db_len <= 0 {
            return -1;
        }

        let mut candidates = Vec::with_capacity(db_len as usize);
        for i in 0..db_len {
            if let Ok(obj) = env.get_object_array_element(&db, i) {
                let arr = JByteArray::from(obj);
                if let Ok(bytes) = env.convert_byte_array(arr) {
                    let mut temp = MyTemplate::new(i as u32);
                    if temp.load_bytes(&bytes) {
                        candidates.push(temp);
                    }
                }
            }
        }

        let matcher = MatchMany::<MyTemplate>::new();
        let (best_score, best_cand) = matcher.one_many(&probe_template, &candidates);

        if !result_score.is_null() {
            let score_arr = [best_score as i8];
            let _ = env.set_byte_array_region(&result_score, 0, &score_arr);
        }

        match best_cand {
            Some(c) => *c.id() as jint,
            None => -1,
        }
    }))
    .unwrap_or(-1)
}

/// Java: `public static native byte[] matchManyMany(byte[][] db);`
#[no_mangle]
pub extern "system" fn Java_io_github_alcasha_alcafis_Alcafis_matchManyMany<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    db: JObjectArray<'local>,
) -> jbyteArray {
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(db_len) = env.get_array_length(&db) else {
            return std::ptr::null_mut();
        };
        if db_len <= 0 {
            return std::ptr::null_mut();
        }

        let mut templates = Vec::with_capacity(db_len as usize);
        for i in 0..db_len {
            if let Ok(obj) = env.get_object_array_element(&db, i) {
                let arr = JByteArray::from(obj);
                if let Ok(bytes) = env.convert_byte_array(arr) {
                    let mut temp = MyTemplate::new(i as u32);
                    if temp.load_bytes(&bytes) {
                        templates.push(temp);
                    }
                }
            }
        }

        let n = templates.len();
        let mut scores = vec![0u8; n * n];
        let matcher = MatchMany::<MyTemplate>::new();
        matcher.many_many(&mut scores, &templates);

        env.byte_array_from_slice(&scores)
            .map(|a| a.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

/// Java: `public static native byte[] imageToIso(byte[] imageBytes);`
#[no_mangle]
pub extern "system" fn Java_io_github_alcasha_alcafis_Alcafis_imageToIso<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
    image_bytes: JByteArray<'local>,
) -> jbyteArray {
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(bytes) = env.convert_byte_array(image_bytes) else {
            return std::ptr::null_mut();
        };
        let Ok(iso) = convert_image_bytes_to_iso(&bytes) else {
            return std::ptr::null_mut();
        };
        env.byte_array_from_slice(&iso)
            .map(|a| a.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

/// Java: `public static native String renderMinutiae(byte[] isoTemplate);`
#[no_mangle]
pub extern "system" fn Java_io_github_alcasha_alcafis_Alcafis_renderMinutiae<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
    iso_template: JByteArray<'local>,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(bytes) = env.convert_byte_array(iso_template) else {
            return std::ptr::null_mut();
        };
        let Ok(svg) = Render::minutiae_from_iso(&bytes) else {
            return std::ptr::null_mut();
        };
        env.new_string(svg)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

fn make_svg_pair_array<'local>(
    mut env: JNIEnv<'local>,
    svg1: String,
    svg2: String,
) -> jobjectArray {
    let Ok(str_class) = env.find_class("java/lang/String") else {
        return std::ptr::null_mut();
    };
    let Ok(empty) = env.new_string("") else {
        return std::ptr::null_mut();
    };
    let Ok(arr) = env.new_object_array(2, str_class, empty) else {
        return std::ptr::null_mut();
    };
    if let (Ok(s1), Ok(s2)) = (env.new_string(svg1), env.new_string(svg2)) {
        let _ = env.set_object_array_element(&arr, 0, s1);
        let _ = env.set_object_array_element(&arr, 1, s2);
        return arr.into_raw();
    }
    std::ptr::null_mut()
}

/// Java: `public static native String[] renderPairs(byte[] probeIso, byte[] candidateIso);`
#[no_mangle]
pub extern "system" fn Java_io_github_alcasha_alcafis_Alcafis_renderPairs<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
    probe_iso: JByteArray<'local>,
    cand_iso: JByteArray<'local>,
) -> jobjectArray {
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(p_bytes) = env.convert_byte_array(probe_iso) else {
            return std::ptr::null_mut();
        };
        let Ok(c_bytes) = env.convert_byte_array(cand_iso) else {
            return std::ptr::null_mut();
        };
        let Ok((svg1, svg2)) = Render::pairs_from_iso(&p_bytes, &c_bytes) else {
            return std::ptr::null_mut();
        };
        make_svg_pair_array(env, svg1, svg2)
    }))
    .unwrap_or(std::ptr::null_mut())
}

/// Java: `public static native String[] renderAll(byte[] probeIso, byte[] candidateIso);`
#[no_mangle]
pub extern "system" fn Java_io_github_alcasha_alcafis_Alcafis_renderAll<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
    probe_iso: JByteArray<'local>,
    cand_iso: JByteArray<'local>,
) -> jobjectArray {
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(p_bytes) = env.convert_byte_array(probe_iso) else {
            return std::ptr::null_mut();
        };
        let Ok(c_bytes) = env.convert_byte_array(cand_iso) else {
            return std::ptr::null_mut();
        };
        let Ok((svg1, svg2)) = Render::all_from_iso(&p_bytes, &c_bytes) else {
            return std::ptr::null_mut();
        };
        make_svg_pair_array(env, svg1, svg2)
    }))
    .unwrap_or(std::ptr::null_mut())
}
