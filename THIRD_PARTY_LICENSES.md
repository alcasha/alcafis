# Third-Party Licenses & Notices

This project (`alcafis`) is licensed under the MIT License ([LICENSE](LICENSE)).

It is a Rust port and extension of earlier C++ code that was derived from OpenAFIS.
The components below are used under their own licenses, reproduced or referenced here as required.

---

## 1. OpenAFIS

- **Source:** https://github.com/neilharan/openafis
- **License:** BSD 2-Clause
- **Used for:** Delaunay triangulation triplet matching engine, SWAR distance filtering,
  template handling, and SVG minutiae/pair rendering. Portions of this project are
  derived from OpenAFIS source code.

```text
BSD 2-Clause License

Copyright (c) 2020, Neil Haran (@neil_haran)
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

---

## 2. SourceAFIS (Java)

- **Source:** https://github.com/robertvazan/sourceafis-java
- **License:** Apache License, Version 2.0
- **Used for:** Reference for ANSI/INCITS 378-2004 and ISO/IEC 19794-2:2005 template
  structure and parsing concepts.

No source code from SourceAFIS is included in this project; it was consulted as a reference only.

---

## 3. Rust Crate Dependencies

Dependencies are used under their own licenses. Notable direct dependencies:

| Crate | License |
|---|---|
| `delaunator` | ISC |
| `base64` | MIT OR Apache-2.0 |
| `image` | MIT OR Apache-2.0 |
| `jni` | MIT OR Apache-2.0 |
| `once_cell` | MIT OR Apache-2.0 |
| `rayon` | MIT OR Apache-2.0 |
| `pgrx` / `pgrx-tests` | MIT |

This table covers direct dependencies only. The complete list, including transitive
dependencies and their full license texts, is generated from `Cargo.lock` with
[`cargo-about`](https://github.com/EmbarkStudios/cargo-about) and distributed with
release binaries.