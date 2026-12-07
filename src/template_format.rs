pub const MAGIC: [u8; 8] = [b'F', b'M', b'R', 0, b' ', b'2', b'0', 0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateFormat {
    Unknown,
    Iso19794_2_2005,
    Ansi378_2004,
}

pub fn check_magic(t: &[u8]) -> bool {
    t.len() >= 8 && t[..8] == MAGIC
}

pub fn is_iso19794_2(t: &[u8]) -> bool {
    if t.len() < 12 || !check_magic(t) {
        return false;
    }
    let bytes01 = u16::from_be_bytes([t[8], t[9]]);
    if bytes01 >= 26 {
        return false;
    }
    if bytes01 > 0 {
        return true;
    }
    let bytes23 = u16::from_be_bytes([t[10], t[11]]);
    bytes23 >= 24
}

pub fn is_ansi378(t: &[u8]) -> bool {
    if t.len() < 12 || !check_magic(t) {
        return false;
    }
    let bytes01 = u16::from_be_bytes([t[8], t[9]]);
    if bytes01 >= 26 {
        return true;
    }
    if bytes01 > 0 {
        return false;
    }
    let bytes23 = u16::from_be_bytes([t[10], t[11]]);
    bytes23 < 24
}

pub fn identify(buf: &[u8]) -> TemplateFormat {
    if buf.len() < 8 {
        return TemplateFormat::Unknown;
    }
    if is_iso19794_2(buf) {
        TemplateFormat::Iso19794_2_2005
    } else if is_ansi378(buf) {
        TemplateFormat::Ansi378_2004
    } else {
        TemplateFormat::Unknown
    }
}

pub fn convert_ansi_to_iso(ansi: &[u8]) -> Result<Vec<u8>, &'static str> {
    if ansi.len() < 26 {
        return Err("Input too short");
    }
    if ansi[..8] != MAGIC {
        return Err("Invalid ANSI magic");
    }

    let mut iso = Vec::with_capacity(ansi.len() + 2);
    iso.extend_from_slice(&MAGIC);

    let iso_record_len = ansi.len() as u16;
    iso.extend_from_slice(&iso_record_len.to_be_bytes());
    iso.extend_from_slice(&[0u8; 6]); // Vendor, Subformat, Sensor
    iso.extend_from_slice(&ansi[12..20]); // Width, Height, ResX, ResY
    iso.push(ansi[20]); // Finger count
    iso.push(0); // Reserved

    iso.extend_from_slice(&ansi[26..]);
    Ok(iso)
}
