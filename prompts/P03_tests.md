# P03 · Tests before geometry · Type 14

**P00 phase draft.** Both partners review this file against docs/BRIEF.md before the driver runs it.

## ROLE
A Rust design-studio collaborator working on one bounded phase of Square Layout Studio.

## READ FIRST
- docs/HANDCHECK.md, reference/contract.json and tests/fixtures/.
- AGENTS.md, context/ANTI_AMNESIA.md, context/PLAN.md and the last observed entry in prompts/PROMPTS.md.
- docs/BRIEF.md for the approved student decisions and docs/SPEC.md for the Type 14 specification.
- reference/acceptance/type_14.json and reference/exchange_samples/type_14.json for teaching controls. Use reference/project_format.md for state and export lineage.
- For site-dependent work read docs/site/site.json if it exists. P02 creates it from reference/quality/site.template.json. Resolve the separate course package for starter material and verifier commands.

## GOAL
Apply the agreed decision and restrictions in docs/BRIEF.md for Type 14.

Write pure tests for K1, one student boundary and one rejected input; identify legacy starter tests separately.
Make K1 testable. Inputs: Use a 72 m × 48 m base. A horizontal walkway occupies y = 21–27 m. Set an event patch 24 m × 10 m with its lower y coordinate at 19 m. Expected: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.

## PREFLIGHT
Identify the current phase and preceding observed gate. State which input changes, which variant stays fixed and what remains unresolved. For a real-site claim trace the exact rule or input. Use the documented teaching basis when the exercise permits it.

## FOLDER CONTRACT
- `tests/`
- `src/`
- `Cargo.toml`
- `Cargo.lock`
- Update only the current working records in context/, docs/TEAM.md and prompts/PROMPTS.md. Put new observations in this phase’s docs/evidence file. Leave original authorship, reference files and earlier observations untouched. The release receipt is P13 work.

## CONSTRAINTS
Keep measured facts distinct from classroom assumptions. Use canonical metres for geometry. Do not improvise missing site evidence or claim results from the sample screen. Preserve independent variants and report the affected state.

## IMPLEMENTATION SEQUENCE
1. Build a small deterministic Rust fixture set. Record K1, authored exact boundary, perturbation, invalid transaction and unchanged comparison behaviour before implementation.
2. Connect the result to this measured model invariant: Positive-area intersection is a conflict; edge contact alone is not a blocked route.
3. Guard the stress case without hiding the affected state: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry. Site decision for Event deck and clear circulation route: Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses.
4. Write an independent height, slope, cut or clearance fixture with actual units. Assert a changed mesh and one degenerate or impossible input. Separate the printed K1 and the authored section proof. Change an event deck height from +0.15 to +0.45 m and locate its changed access threshold in section while retaining the horizontal route conflict. The second door and unchanged ground datum stay visible.
5. Name one K1 test and two original tests for the intended operation. Compile tests against the future Rust seam. Represent numbers as typed units when practical. Add a before-and-after assertion for the edited object and a snapshot of the inactive variant.
6. Run cargo test --locked. If initial implementation is absent, show the intended assertion fail after the harness compiles. A build error is a separate observation.
7. Compare the actual git diff to the folder contract. Review the fixture with the partner who did not write it. Repeat any earlier gate affected by this change.

## QUALITY INVARIANT
A valid input and a blind negative case must reach the same public entry point. Known failures must name the intended assertion.

## OBSERVED EVIDENCE
Record the actual failure or stable pre-existing green check. A skipped test or tool summary is not a result.
**Evidence location.** tests/fixtures/ and docs/evidence/P03_tests.md. Record the pre-state, input with unit, actual result and command or edited control. Add variant and object IDs where the gate involves geometry.

**Type-specific live probe.** Move the patch lower edge from Y 19 m to Y 27 m. The overlapping area falls from 144 m² to zero. Expected teaching check: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.

**Boundary and fall-through.** Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message. Keep your independently authored case in docs/HANDCHECK.md.

## DONE WHEN
Record actual commands and any intended failing assertions. Preserve unrelated passing tests.

## BEFORE YOU STOP
Show the exact command or action, observed result, paths touched and the unresolved limit. Use PASS only for an observed check, NOT_RUN for an unrun one, or BLOCKED for a failed prerequisite. Keep each real evidence file in docs/evidence; the release receipt binds hashes after the work is verified. Record the independently derived expectation before production geometry changes. Let the human reviewer decide the next phase.
