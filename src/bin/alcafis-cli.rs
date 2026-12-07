use base64::{engine::general_purpose, Engine as _};
use alcafis::fingerprint::Fingerprint;
use alcafis::image_to_iso::convert_image_file_to_iso;
use alcafis::match_many::MatchMany;
use alcafis::matcher::MatchSimilarity;
use alcafis::render::Render;
use alcafis::template::Template;
use alcafis::template_iso19794_2_2005::TemplateIso19794_2_2005;
use std::env;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process;

type MyTemplate = TemplateIso19794_2_2005<u32, Fingerprint>;

struct UserRecord {
    user: String,
    index: i32,
    fmr_data: Vec<u8>,
}

fn decode_base64(input: &str) -> Vec<u8> {
    let cleaned: String = input
        .chars()
        .take_while(|&c| c != '=' && (c.is_ascii_alphanumeric() || c == '+' || c == '/'))
        .collect();

    if cleaned.is_empty() {
        return Vec::new();
    }

    general_purpose::STANDARD_NO_PAD
        .decode(&cleaned)
        .or_else(|_| general_purpose::STANDARD.decode(input.trim()))
        .unwrap_or_default()
}

/// Accepts either a file path to a binary .iso file or a raw Base64-encoded ISO string.
fn load_iso_arg(arg: &str) -> Vec<u8> {
    if Path::new(arg).is_file() {
        fs::read(arg).unwrap_or_default()
    } else {
        decode_base64(arg)
    }
}

fn load_csv(filename: &str) -> Vec<UserRecord> {
    let mut records = Vec::new();
    let file = match File::open(filename) {
        Ok(f) => f,
        Err(_) => {
            eprintln!("Could not open file: {filename}");
            return records;
        }
    };

    let reader = BufReader::new(file);
    let mut lines = reader.lines();

    // Skip header
    let _ = lines.next();

    for line in lines.map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let mut parts = trimmed.splitn(4, ',');
        if let (Some(user), Some(idx_str), Some(b64_data)) =
            (parts.next(), parts.next(), parts.next())
        {
            let index = idx_str.trim().parse::<i32>().unwrap_or(0);
            let fmr_data = decode_base64(b64_data.trim());
            records.push(UserRecord {
                user: user.to_string(),
                index,
                fmr_data,
            });
        }
    }

    records
}

fn match_one_one(probe: &[u8], candidate: &[u8]) -> f64 {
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

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage:");
        println!("  1:1 match       -> alcafis-cli 11 <base64_probe> <base64_candidate>");
        println!("  1:N match       -> alcafis-cli 1n <base64_probe> <db.csv>");
        println!("  img2iso         -> alcafis-cli img2iso <image.png|jpg> [output.iso]");
        println!("  render-minutiae -> alcafis-cli render-minutiae <iso_or_b64> [out.svg]");
        println!("  render-pairs    -> alcafis-cli render-pairs <probe_iso_or_b64> <cand_iso_or_b64> <out1.svg> <out2.svg>");
        println!("  render-all      -> alcafis-cli render-all <probe_iso_or_b64> <cand_iso_or_b64> <out1.svg> <out2.svg>");
        process::exit(1);
    }

    let mode = args[1].as_str();

    match (mode, args.len()) {
        ("11", 4) => {
            let probe = load_iso_arg(&args[2]);
            let cand = load_iso_arg(&args[3]);
            if probe.is_empty() || cand.is_empty() {
                eprintln!("Error: Invalid input");
                process::exit(1);
            }

            let score = match_one_one(&probe, &cand);
            println!("1:1 Match Score: {score}");
        }
        ("1n", 4) => {
            let probe = load_iso_arg(&args[2]);
            let db = load_csv(&args[3]);

            if db.is_empty() {
                eprintln!("Error: Database is empty or file not found");
                process::exit(1);
            }

            let mut probe_template = MyTemplate::new(0);
            if probe.is_empty() || !probe_template.load_bytes(&probe) {
                println!("No match found in CSV database.");
                return;
            }

            let mut candidates = Vec::with_capacity(db.len());
            for (i, rec) in db.iter().enumerate() {
                if !rec.fmr_data.is_empty() {
                    let mut temp = MyTemplate::new(i as u32);
                    if temp.load_bytes(&rec.fmr_data) {
                        candidates.push(temp);
                    }
                }
            }

            let matcher = MatchMany::<MyTemplate>::new();
            let (result_score, winner) = matcher.one_many(&probe_template, &candidates);

            if let Some(cand) = winner {
                let winner_idx = *cand.id() as usize;
                if winner_idx < db.len() {
                    println!("Match Found!");
                    println!("User: {}", db[winner_idx].user);
                    println!("Index: {}", db[winner_idx].index);
                    println!("Score: {result_score}");
                    return;
                }
            }

            println!("No match found in CSV database.");
        }
        ("img2iso", 3) | ("img2iso", 4) => {
            let input_path = &args[2];
            match convert_image_file_to_iso(input_path) {
                Ok(iso_bytes) => {
                    if args.len() == 4 {
                        let output_path = &args[3];
                        if let Err(e) = fs::write(output_path, &iso_bytes) {
                            eprintln!("Error writing ISO file: {e}");
                            process::exit(1);
                        }
                        println!(
                            "Saved ISO 19794-2:2005 template ({} bytes) to {}",
                            iso_bytes.len(),
                            output_path
                        );
                    } else {
                        println!("{}", general_purpose::STANDARD.encode(&iso_bytes));
                    }
                }
                Err(e) => {
                    eprintln!("Error converting image: {e}");
                    process::exit(1);
                }
            }
        }
        ("render-minutiae", 3) | ("render-minutiae", 4) => {
            let iso = load_iso_arg(&args[2]);
            match Render::minutiae_from_iso(&iso) {
                Ok(svg) => {
                    if args.len() == 4 {
                        if let Err(e) = fs::write(&args[3], &svg) {
                            eprintln!("Error writing SVG: {e}");
                            process::exit(1);
                        }
                        println!("Saved minutiae SVG to {}", args[3]);
                    } else {
                        println!("{svg}");
                    }
                }
                Err(e) => {
                    eprintln!("Error rendering minutiae: {e}");
                    process::exit(1);
                }
            }
        }
        ("render-pairs", 6) => {
            let probe = load_iso_arg(&args[2]);
            let cand = load_iso_arg(&args[3]);
            match Render::pairs_from_iso(&probe, &cand) {
                Ok((svg1, svg2)) => {
                    if let Err(e) = fs::write(&args[4], &svg1) {
                        eprintln!("Error writing {}: {e}", args[4]);
                        process::exit(1);
                    }
                    if let Err(e) = fs::write(&args[5], &svg2) {
                        eprintln!("Error writing {}: {e}", args[5]);
                        process::exit(1);
                    }
                    println!("Saved matched pairs SVGs to {} and {}", args[4], args[5]);
                }
                Err(e) => {
                    eprintln!("Error rendering pairs: {e}");
                    process::exit(1);
                }
            }
        }
        ("render-all", 6) => {
            let probe = load_iso_arg(&args[2]);
            let cand = load_iso_arg(&args[3]);
            match Render::all_from_iso(&probe, &cand) {
                Ok((svg1, svg2)) => {
                    if let Err(e) = fs::write(&args[4], &svg1) {
                        eprintln!("Error writing {}: {e}", args[4]);
                        process::exit(1);
                    }
                    if let Err(e) = fs::write(&args[5], &svg2) {
                        eprintln!("Error writing {}: {e}", args[5]);
                        process::exit(1);
                    }
                    println!("Saved minutiae + pairs SVGs to {} and {}", args[4], args[5]);
                }
                Err(e) => {
                    eprintln!("Error rendering all: {e}");
                    process::exit(1);
                }
            }
        }
        _ => {
            eprintln!("Invalid mode or arguments.");
            process::exit(1);
        }
    }
}
