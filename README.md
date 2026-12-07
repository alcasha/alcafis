# Alcafis

Fast, cross-platform fingerprint minutiae matching library written in Rust with **C FFI**, **Java JNI**, **CLI**, and **PostgreSQL (`pgrx`)** extension support.

## Features

- **Fingerprint Matching:** 1:1, 1:N (parallelized via `rayon`), and N:N cross-matching using Delaunay triangulation triplets and SWAR filtering.
- **Template Standards:** Native parsing and detection for **ISO/IEC 19794-2:2005**, **ANSI/INCITS 378-2004**, and debug CSV templates.
- **Image to ISO Conversion:** Pure-Rust extraction pipeline (normalization, foreground segmentation, orientation estimation, adaptive binarization, Zhang-Suen thinning, Crossing Number extraction) converting JPG/PNG images into ISO 19794-2:2005 templates.
- **SVG Visualization:** Render extracted minutiae, matched pairs, or combined overlays as SVG.
- **Multi-Language Bindings:**
  - **C / C++ FFI** (`include/alcafis.h`)
  - **Java JNI** (`io.github.alcasha.alcafis.Alcafis`)
  - **PostgreSQL Extension** (`pg_alcafis` via `pgrx`)
  - **Standalone CLI** (`alcafis-cli`)

---

## Project Structure

```text
alcafis/
├── Cargo.toml                          # Core Rust library (`cdylib` + `rlib`) & CLI
├── include/alcafis.h                   # C/C++ FFI header
├── java/io/github/alcasha/alcafis/
│   └── Alcafis.java                    # Java JNI wrapper class
├── src/
│   ├── lib.rs                          # Library root + C FFI exports
│   ├── jni_bridge.rs                   # JNI bindings (behind `jni` feature)
│   ├── image_to_iso.rs                 # JPG/PNG -> ISO 19794-2:2005 extractor
│   ├── render.rs                       # SVG minutiae & pair renderer
│   ├── matcher.rs / match_many.rs      # Local/global triplet matcher & rayon pool
│   └── bin/alcafis-cli.rs              # Standalone CLI
├── pg_alcafis/                         # PostgreSQL extension (`pgrx` 0.20.1)
└── .github/workflows/
    ├── ci.yml                          # Lint, test, native matrix & PG16 build (`dev` & `main`)
    └── release.yml                     # Cross-platform release packaging (`main` & `v*` tags)
```

---

## Building Library & CLI

```bash
cargo build --release
```

Outputs under `target/release/`:
- Shared library: `libalcafis.so` (Linux), `alcafis.dll` (Windows), `libalcafis.dylib` (macOS)
- CLI binary: `alcafis-cli` (`alcafis-cli.exe` on Windows)

To build without JNI support:
```bash
cargo build --release --no-default-features
```

---

## CLI Usage

ISO arguments accept either a `.iso` file path or a Base64-encoded ISO string.

```bash
# 1:1 Match
./target/release/alcafis-cli 11 <probe_iso_or_b64> <candidate_iso_or_b64>

# 1:N Match against CSV (columns: user,index,base64_fmr)
./target/release/alcafis-cli 1n <probe_iso_or_b64> <db.csv>

# Convert JPG/PNG image to ISO 19794-2:2005 (file or Base64 stdout)
./target/release/alcafis-cli img2iso finger.png finger.iso
./target/release/alcafis-cli img2iso finger.jpg

# Render minutiae SVG
./target/release/alcafis-cli render-minutiae finger.iso minutiae.svg

# Render matched pairs only
./target/release/alcafis-cli render-pairs probe.iso cand.iso probe_pairs.svg cand_pairs.svg

# Render minutiae + matched pairs
./target/release/alcafis-cli render-all probe.iso cand.iso probe_all.svg cand_all.svg
```

---

## Java (JNI) Usage

Compile `Alcafis.java` and point `java.library.path` to the compiled `alcafis` shared library:

```java
import io.github.alcasha.alcafis.Alcafis;
import java.nio.file.Files;
import java.nio.file.Path;

byte[] img1 = Files.readAllBytes(Path.of("finger1.png"));
byte[] img2 = Files.readAllBytes(Path.of("finger2.png"));

byte[] iso1 = Alcafis.imageToIso(img1);
byte[] iso2 = Alcafis.imageToIso(img2);

double score = Alcafis.match(iso1, iso2);
String svg = Alcafis.renderMinutiae(iso1);
String[] pairSvgs = Alcafis.renderAll(iso1, iso2);
```

Run with:
```bash
java -Djava.library.path=./target/release YourMainClass
```

---

## PostgreSQL Extension (`pg_alcafis`)

### Prerequisites
Install `cargo-pgrx` matching `pg_alcafis/Cargo.toml` (`0.20.1`):
```bash
cargo install --locked cargo-pgrx --version 0.20.1
cargo pgrx init --pg16 $(which pg_config)
```

### Install Extension
```bash
cd pg_alcafis
cargo pgrx install --release
```

### SQL Examples
```sql
CREATE EXTENSION pg_alcafis;

-- 1:1 similarity score
SELECT alcafis_match(probe_iso, candidate_iso);

-- 1:N search across a table (parallel-safe)
SELECT user_id, alcafis_match($1, fmr_template) AS score
FROM fingerprints
WHERE alcafis_match($1, fmr_template) >= 40
ORDER BY score DESC
LIMIT 1;

-- Convert uploaded JPG/PNG bytea to ISO template
INSERT INTO fingerprints (user_id, fmr_template)
VALUES (101, alcafis_image_to_iso($1));

-- Detect template format or convert ANSI 378-2004 to ISO 19794-2:2005
SELECT alcafis_identify_format(fmr_template) FROM fingerprints;
SELECT alcafis_ansi_to_iso(ansi_template);

-- Render SVG visualizations
SELECT alcafis_render_minutiae(fmr_template) FROM fingerprints WHERE user_id = 101;
SELECT * FROM alcafis_render_all(probe_iso, candidate_iso);
```

---

## Roadmap

- [x] Core Delaunay triangulation triplet matcher (1:1, 1:N, N:N)
- [x] ISO/IEC 19794-2:2005 & ANSI/INCITS 378-2004 parser and format detection
- [x] Baseline JPG/PNG to ISO 19794-2:2005 extractor & SVG renderer
- [x] C FFI (`alcafis.h`), Java JNI wrapper, standalone CLI, and PostgreSQL (`pgrx`) extension
- [ ] **SIMD Acceleration:** Implement `TripletSIMD` using portable SIMD for faster triplet filtering and scoring
- [ ] **Image Extraction Quality:** Add 2D Gabor filtering, ridge frequency estimation, and spur/bridge pruning for noisy sensor images
- [ ] **Pre-Parsed 1:N Index:** Add persistent in-memory template handles for C/JNI and index/cache support in `pg_alcafis`
- [ ] **Multi-Finger & ISO 19794-2:2011 Support:** Score across all finger views in a template and add ANSI 378-2004 serialization
- [ ] **Benchmarks & Test Fixtures:** Add synthetic FMR test suites and `criterion` performance benchmarks
- [ ] **Package Distribution:** Publish crate to `crates.io` and add Python (`PyO3`) / WebAssembly bindings

## Branching & CI/CD (`dev` -> `main`)

- **`dev`**: Active integration branch. Every push and PR triggers `.github/workflows/ci.yml` (`rustfmt`, `clippy`, `cargo test`, Linux/Windows/macOS release builds, and `pg_alcafis` PostgreSQL 16 packaging), and pushes can publish pre-releases via `semantic-release`.
- **`main`**: Stable release branch. Merging `dev` into `main` runs CI and triggers `.github/workflows/release.yml` (`semantic-release`), which analyzes Conventional Commits (`feat:`, `fix:`, `BREAKING CHANGE:`), bumps `Cargo.toml` and `pg_alcafis/Cargo.toml` versions, updates `CHANGELOG.md`, creates the `v*` Git tag/release, and attaches cross-platform Linux, Windows, and macOS archives.

## Acknowledgments

This project is a Rust port and extension of earlier C++ work derived from:

- **[OpenAFIS](https://github.com/neilharan/openafis)** — Core Delaunay triangulation triplet matching engine, SWAR distance filtering, and SVG minutiae/pair rendering.
- **[SourceAFIS (Java)](https://github.com/robertvazan/sourceafis-java)** — Reference for ANSI 378-2004 / ISO 19794-2:2005 template parsing and biometric format handling.

## License

Licensed under the [MIT License](LICENSE).
See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for upstream license details and dependency attributions.
