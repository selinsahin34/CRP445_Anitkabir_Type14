# P06 drawing evidence

## Scope

Type 14 classroom model. P05 browser checks and pair review are recorded in P05. P06 changed the Rust drawing response and the views in the Type 14 editor. The 72 × 48 m site, two illustrative entrances, seating and trees are teaching data. Geographical north and site access measurements remain unresolved. The baseline band stayed at Y = 21–27 m, and B / event-b was held at X = 40 m, Y = 19 m.

## Observed checks

- PASS: ran `cargo fmt --check`, `cargo test --locked` (11 starter and 6 Type 14 tests) with `CARGO_TARGET_DIR=target/p06`, and `node --check` on the inline script. Used a separate Cargo target because the P05 executable was running.
- PASS: started `cargo run --locked` with `CRP445_PORT=7436` and opened `/type14` in the VS Code browser. A / event-a started at Y = 19 m, footprint 240.00 m², overlap 144.00 m² and threshold +0.15 m. The measured plan showed the hatch, A–A′ trace at Y = 24 m, local axes and a 10 m scale bar. The section showed a 24.00 m dimension, both entrance labels and the Z = 0.00 m datum.
- PASS: selected `Sağa döndür`. The azimuth changed from −35° to −20°, and the A/B comparison showed both IDs at the same −20° azimuth and 35° elevation. After moving only A / event-a to Y = 27 m, the footprint stayed at 240.00 m² and the overlap fell to 0.00 m². The plan and orbit lost the hatch, and the section reported that the deck was outside the cut. Undo restored the deck in the section with the 24.00 m dimension and +0.15 m threshold.
- PASS: posted three model edits to `/api/type14`. Height +0.45 m produced the four section points with a 24 m X span, Z = 0 m at the base, Z = +0.45 m at the top and 144 m² overlap. Y = 27 m returned an empty deck cut and zero overlap. Moving the band start to Y = 23 m moved the cut and its vertices to Y = 26 m.
- Approximate visual cross-check in the browser capture: the deck dimension line spans about 104 displayed pixels and the 10 m scale bar about 43 pixels, giving roughly 24 m. Independent external measurement remains NOT_RUN.

## Open checks

- Partner fixture/diff review, saved screenshot files, and print preview are NOT_RUN. The editor has printable matched square A/B views and a measured plan/section. Accepted two-sheet A3 export and save/reopen remain P08 work.
- Site preflight remains BLOCKED by unresolved site evidence.

## P06 follow-up

- PASS: Chromium on port 7437 at a 1200 × 900 viewport. The 10 m SVG scale-bar ratio remeasured a 24.00 m platform section. Inspected the A′ edge label, two entrance labels and the common A/B azimuth and elevation labels in the captured drawings.
- PASS: browser-generated print output contained two A3 landscape pages. The print layout uses the selected measured plan and cut on the first page and the matched square A/B axonometrics on the second. This browser print check is a P06 drawing check. Accepted project PDF export is tracked in P08.
- PASS: shared camera stayed at −20° azimuth and 35° elevation across the A/B switch. A / event-a at Y = 27 m removed the overlap and cut intersection, while B / event-b stayed at Y = 19 m with identical orbit markup. Undo restored 144.00 m². Raising A to +0.45 m preserved 144.00 m², and both entrances remained labelled. Width −1 m was refused, and X = 70 m showed the draft warning in both the editor and A comparison drawing.
- Screenshots: [K1 measured plan](../screenshots/P06_plan_K1.png), [K1 cut](../screenshots/P06_section_K1.png), [matched axonometrics](../screenshots/P06_matched_axonometrics.png).
- Partner fixture and diff review remains NOT_RUN. The independent AutoCAD check and unresolved real-site inputs are still open.
