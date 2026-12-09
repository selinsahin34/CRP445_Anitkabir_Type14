# P09 signature decision

**SKIPPED on 2026-12-09.** The optional weekday/event-day service-route extension does not resolve the approved centre-versus-edge question under the current evidence. Service access, timetable and permissions are unresolved. No independent time-state model was attempted. The decision remains based on the fixed K1 classroom walking band.

## Observed core regression

- PASS: `cargo fmt --check` and `cargo test --locked` with `CARGO_TARGET_DIR=target/p08-final` (20 tests).
- PASS: posted the two placements from `docs/exports/project.json` to `/api/type14/study` on port 7440. A / event-a at Y = 19 m had 240 m² footprint and 144 m² overlap. Moving only A to Y = 27 m reduced overlap to 0 m². The full B / event-b drawing response remained identical.
- PASS: the study rejected −1 m width with HTTP 422. The portable project endpoint rejected the wrong unit `ft` with HTTP 422 and returned the valid edited project unchanged when it was submitted again.
- PASS: the portable scene returned A / event-a with Y = 27 m. The same valid state generated a two-page PDF. The K1 exchange remained 144 m².
- The optional signature hold-out was SKIPPED. Pair review of this decision remains NOT_RUN. Real-site preflight remains BLOCKED.

Paths changed: docs/DECISION.md, docs/evidence/P09_signature.md, prompts/PROMPTS.md and context/PLAN.md.
