# P05 editor — in progress

- Teaching basis: 72 × 48 m square; event-a at (0, 19) m, 24 × 10 m and +0.15 m, route y=21–27 m. Alternative B is held separately. This is not verified site geometry.
- The editor exposes selected IDs, route position and width, cancel and one-step undo per alternative. Rust returns the positive-area intersection rectangle for the plan hatching; edge contact returns no intersection. The 3D ground and trees remain illustrative.
- `cargo fmt --check`: PASS. `cargo test --locked` with `CARGO_TARGET_DIR=target/p04-section`: PASS, 11 starter and 6 Type 14 tests. `node --check` on extracted page script: PASS.
- `cargo run --locked` on port 7435 and GET `/type14`: HTTP 200. Direct POST `/api/type14` for K1: footprint 240 m², overlap 144 m², intersection x=0, y=21, width=24, depth=6 m, threshold +0.15 m. This is an API check, not a browser interaction.
- NOT_RUN: visual rendering, live select/edit/reject/recover, keyboard-only and narrow viewport checks, partner fixture review. P05 is incomplete. The release site preflight remains BLOCKED by unresolved site assumptions and access data.