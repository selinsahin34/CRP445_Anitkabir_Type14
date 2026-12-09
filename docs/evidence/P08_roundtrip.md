# P08 round-trip and output evidence

## Scope

Type 14 K1 teaching site, 72 × 48 m, local Z = 0 m and band Y = 21–27 m. P07 implemented and verified the browser checkpoint. P06/P07 pair and navigator reviews remain open. P08 adds versioned portable JSON, atomic opening, and Rust output surfaces. The real site remains BLOCKED for release preflight.

## Observed checks

- PASS: `cargo fmt --check`, `cargo test --locked` in `target/p08` (20 tests), inline script `node --check` and `git diff --check`.
- PASS: started `cargo run --locked` on port 7439. Exported [project](../exports/project.json), [selected XYZ](../exports/model_3d.json), [K1 exchange](../exports/exchange.json) and [two-sheet atlas](../exports/drawing.pdf) through the Type 14 Rust endpoints. The saved pair is A / event-a at X = 24 m, Y = 19 m and B / event-b at X = 24 m, Y = 27 m. Both decks are 24 × 10 m at +0.15 m. Selected A has 240 m² footprint and 144 m² overlap. Exchange reports the fixed K1 value 144 m2.
- PASS: in a fresh Chromium profile at `/type14`, opened a project selecting B / event-b with Y = 23 m, width 20 m and height +0.45 m. The inspector showed 200.00 m² footprint and 80.00 m² overlap. Wrong-unit and malformed JSON files were refused while this selection and result remained. Unsupported version and duplicate IDs were also rejected in automated tests.
- PASS: switched to A and moved Y from 19 m to 27 m. Overlap fell from 144 to 0 m² while B's drawing stayed identical. Then set width 8 m and Y = 11.05 m, resulting in 0.40 m² overlap. Rejected width −1 m in the browser, downloaded the project, reloaded, and reopened the file. A still had an 8 m edge and 0.40 m² overlap, and B retained its ID and previously opened geometry. Also downloaded XYZ, drawing PDF and teaching exchange through their editor controls.
- PASS: draft X = 70 m saved as a project; the same evaluated pair was refused for XYZ and drawing export.
- PASS: rendered and visually inspected the A atlas and changed B technical sheet with PyMuPDF. Both PDFs had two 420 × 297 mm vector pages, embedded fonts and selectable captions. Measured the 10 m bar at 40 mm on sheet 2 (1:250). A's deck width measured 96 mm (24 m); B's changed width measured 80 mm (20 m). Selectable XYZ ranges of 0.00–0.15 m and 0.00–0.45 m matched the respective Rust meshes. These are digital PDF measurements.
- Files touched in P08: `src/lib.rs`, `src/main.rs`, `src/square.rs`, `src/square_project.rs`, `src/print.rs`, `src/print/type14.rs`, `src/type14.html`, `tests/type14_exchange.rs`, `docs/SPEC.md`, the four output files, and current phase records. Earlier phase changes were already present in the working tree.

## Open checks

- Independent partner fixture/diff review and independent AutoCAD measurement remain NOT_RUN. Release site verification remains BLOCKED. The exports use the K1 classroom basis. The studio board and release receipt are outside this check.

## P08 final lineage check

- PASS: on port 7440, the regenerated scene reports `project_schema = crp445.studio.14/1` and the exact selected variant. Both pages of the PDF identify the source schema, and sheet 2 identifies the selected variant and deck.
- PASS: repeated digital vector measurement and visual review on the regenerated atlas and a changed B sheet. A measured 96 mm wide on the plan (24 m), while B measured 80 mm (20 m). The bar remained 40 mm on both. The Z ranges of 0.00–0.15 m and 0.00–0.45 m matched their scenes.
- PASS: a saved pair with A at X = 70 m and B selected reopened with both states intact. Rust returned HTTP 422 for scene and PDF export of that pair. `cargo fmt --check`, all 20 tests and `git diff --check` passed.
- Partner review remains NOT_RUN. The real-site preflight remains BLOCKED.
