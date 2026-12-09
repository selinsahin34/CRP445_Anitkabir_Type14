# P01 starter smoke check

- Environment: Windows, Rust 1.100.1 and Cargo 1.100.1, x86_64-pc-windows-msvc, Visual Studio Build Tools 2022 and Windows SDK 10.0.26100.0.
- `cargo fmt --check`: PASS, exit code 0.
- `cargo test --locked`: PASS, 11 tests passed and 0 failed. These are generic starter tests, not evidence that the project-specific Type 14 geometry has been implemented.
- `cargo run --locked`: PASS for server start, printed http://127.0.0.1:7431/; an HTTP request returned 200. The user captured the first render on the desktop; the identical file was copied to [P01_first_render.png](P01_first_render.png).
- Inspector edit, generic starter, PASS: in A, Mass 1 X changed from 6 m to 7 m and the editor reported `Geometry accepted.` B remained at X 29 m. In B, X changed from 29 m to 30 m and was accepted; switching back to A showed X 7 m. Both retained 22 m width, 10 m depth, 220 m² footprint and 880 m² gross floor area. This is the teaching mass, not the proposed event deck.
- Site boundary, generic starter, PASS: with A width 22 m and site width 60 m, applying X 38.1 m produced `Mass 1 extends beyond the site. Draft only.` The footprint and GFA became `Not reported`, exports were disabled, and B still showed 880 m². Undo returned A to X 7 m and accepted geometry.
- Invalid input, generic starter: setting A width to -1 m and applying produced the browser validation message `Değer 1 veya daha büyük olmalıdır.` The displayed previous 220 m² footprint remained; the field was then restored to 22 m. This does not verify the pair's separate platform rejection case or save/reopen behavior.
- Rust/UI seam: `web/index.html` posts candidate project state to `/api/render`; `src/main.rs` handles that endpoint and `src/lib.rs` validates and reviews variants, computes assessments, and generates the SVG. PDF generation uses `pdf-writer` 0.14; bundled Source Sans 3 has an SIL OFL 1.1 license recorded in `assets/print/`.
- Asude reports reviewing P01 on the same computer used by Selin; no additional approval or review detail is claimed.
- Type 14 K1 live probe and the pair-authored boundary and rejection cases: NOT_RUN. The running starter is the generic rectangle example; it is not the Anıtkabir implementation.
- Site measurements and access permission remain pending. The P01 gate remains incomplete; consult Git history for the lockfile's commit status.
