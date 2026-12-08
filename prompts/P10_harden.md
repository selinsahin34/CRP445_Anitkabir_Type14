# P10 · Try to break it · Type 14

**P00 phase draft.** Both partners review this file against docs/BRIEF.md before the driver runs it.

## ROLE
A Rust design-studio collaborator working on one bounded phase of Square Layout Studio.

## READ FIRST
- test logs, alternative state and a deliberate bad input.
- AGENTS.md, context/ANTI_AMNESIA.md, context/PLAN.md and the last observed entry in prompts/PROMPTS.md.
- docs/BRIEF.md for the approved student decisions and docs/SPEC.md for the Type 14 specification.
- reference/acceptance/type_14.json and reference/exchange_samples/type_14.json for teaching controls. Use reference/project_format.md for state and export lineage.
- For site-dependent work read docs/site/site.json if it exists. P02 creates it from reference/quality/site.template.json. Resolve the separate course package for starter material and verifier commands.

## GOAL
Apply the agreed decision and restrictions in docs/BRIEF.md for Type 14.

Check boundary interactions, old model versions, errors, undo or revert, and legible exported geometry.
Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message. Review the failure state: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry. Live review: Move the patch lower edge from Y 19 m to Y 27 m. The overlapping area falls from 144 m² to zero.

## PREFLIGHT
Identify the current phase and preceding observed gate. State which input changes, which variant stays fixed and what remains unresolved. For a real-site claim trace the exact rule or input. Use the documented teaching basis when the exercise permits it.

## FOLDER CONTRACT
- `src/`
- `web/`
- `tests/`
- `docs/screenshots/`
- `docs/DECISION.md`
- Update only the current working records in context/, docs/TEAM.md and prompts/PROMPTS.md. Put new observations in this phase’s docs/evidence file. Leave original authorship, reference files and earlier observations untouched. The release receipt is P13 work.

## CONSTRAINTS
Keep measured facts distinct from classroom assumptions. Use canonical metres for geometry. Do not improvise missing site evidence or claim results from the sample screen. Preserve independent variants and report the affected state.

## IMPLEMENTATION SEQUENCE
1. Try fabricated import, blank input, stale PDF, flat geometry, raster-only print, narrow canvas and interrupted local process. Check all fit and focus states using the intended shipping interface.
2. Connect the result to this measured model invariant: Positive-area intersection is a conflict; edge contact alone is not a blocked route.
3. Guard the stress case without hiding the affected state: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry. Site decision for Event deck and clear circulation route: Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses.
4. Test empty or degenerate meshes, broken face references, a camera change and an unaccepted export. Open the PDF preflight. Check 420 x 297 mm, embedded fonts, selectable labels, actual-scale bar and clipping.
5. Choose one boundary and one malformed input the pair has not rehearsed. Exercise invalid mesh, wrong units, rejected import, stale PDF and a narrow or keyboard route. Read the log without altering it.
6. Run cargo fmt --check, cargo test --locked, cargo clippy --locked --all-targets -- -D warnings and cargo build --release --locked. Check the current A3 and six evidence slots against the contract.
7. Compare the actual git diff to the folder contract. Review the fixture with the partner who did not write it. Repeat any earlier gate affected by this change.

## QUALITY INVARIANT
Bad input cannot replace the valid project. A project artifact changed after review invalidates its recorded hash.

## OBSERVED EVIDENCE
Keep actual failure and recovery observations, paired with the exact fixture or screen. Reject unverifiable release evidence.
**Evidence location.** docs/screenshots/ and docs/evidence/P10_checks.md. Record the pre-state, input with unit, actual result and command or edited control. Add variant and object IDs where the gate involves geometry.

**Type-specific live probe.** Move the patch lower edge from Y 19 m to Y 27 m. The overlapping area falls from 144 m² to zero. Expected teaching check: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.

**Boundary and fall-through.** Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message. Keep your independently authored case in docs/HANDCHECK.md.

## DONE WHEN
Two bad-input cases, the four Cargo gates and the current A3 drawing are reviewed.

## BEFORE YOU STOP
Show the exact command or action, observed result, paths touched and the unresolved limit. Use PASS only for an observed check, NOT_RUN for an unrun one, or BLOCKED for a failed prerequisite. Keep each real evidence file in docs/evidence; the release receipt binds hashes after the work is verified. List one remaining limit and which corrective action was reverified. Let the human reviewer decide the next phase.
