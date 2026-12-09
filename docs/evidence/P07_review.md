# P07 studio instruments review

## Scope and preceding gate

P06 had passed the recorded browser, scale and two-page A3 printing checks. P06 pair review remains NOT_RUN, so a P06 closure commit was withheld. Work proceeded on P07 at the user's request. P07 uses the K1 teaching square in local metres. Baseline A and B share X = 24 m to make the comparison a pure Y translation. B starts at Y = 27 m toward the edge. Both hold the same deck dimensions, height, band, datum and camera in the matched comparison. See [decision](../DECISION.md) and [baseline comparison](../screenshots/P07_center_edge.png).

## Observed results

- PASS: ran `cargo test --locked` with `CARGO_TARGET_DIR=target/p07`. 11 starter and 7 Type 14 tests passed, including matched comparison guards, boundary contact, atomic refusal and draft behaviour. Inline JavaScript syntax checked with `node --check`.
- PASS: started `cargo run --locked` with `CRP445_PORT=7438`. Chromium at `/type14` showed A / event-a at X = 24, Y = 19 m and B / event-b at X = 24, Y = 27 m. Both footprints were 240.00 m². The comparison returned 144.00 and 0.00 m², showed both entrance labels in plan and identified B as the lower-overlap placement.
- PASS: applied Y = 27 m to A. Its check became 0.00 m², the comparison reported a tie, and B's drawing markup stayed identical. B still showed Y = 27 m after selection.
- PASS: rotated the camera 15°, froze A and B through Taşı, switched to B, then reloaded the browser page. Restored the checkpoint and recovered selected A, A's Y = 27 m, both alternatives and the camera. Restore submits both states together to Rust before applying the result. The checkpoint persists in the same browser and origin.
- PASS: edited A's height to +0.45 m, which suppressed the placement recommendation until dimensions matched. Width −1 m was refused with the prior area and overlap retained. X = 70 m displayed a draft warning and disabled freeze. Restoring the checkpoint returned X = 24 m and re-enabled freeze.
- PASS: repeated P06's two-page browser print count after adding the comparison table. Inspected the saved comparison screenshot for both IDs, measurement labels and the shared camera.
- Scope: implementation in `src/main.rs`, `src/square.rs` and `src/type14.html`, contract test in `tests/type14_contract.rs`, with the decision, P07 evidence, P07 screenshot and current phase records. P06 changes are still present in the working tree.

## Pending

- Navigator-chosen unprepared edit and independent partner fixture/diff review are NOT_RUN.
- Real-site preflight is BLOCKED by unresolved measurement and access evidence. Independent AutoCAD verification remains NOT_RUN. Portable project exchange and accepted exports remain P08 work.
