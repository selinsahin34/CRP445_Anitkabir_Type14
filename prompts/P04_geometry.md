# P04 · Geometry and live check · Type 14

**P00 phase draft.** Both partners review this file against docs/BRIEF.md before the driver runs it.

## ROLE
A Rust design-studio collaborator working on one bounded phase of Square Layout Studio.

## READ FIRST
- docs/SPEC.md, docs/HANDCHECK.md and tests/.
- AGENTS.md, context/ANTI_AMNESIA.md, context/PLAN.md and the last observed entry in prompts/PROMPTS.md.
- docs/BRIEF.md for the approved student decisions and docs/SPEC.md for the Type 14 specification.
- reference/acceptance/type_14.json and reference/exchange_samples/type_14.json for teaching controls. Use reference/project_format.md for state and export lineage.
- For site-dependent work read docs/site/site.json if it exists. P02 creates it from reference/quality/site.template.json. Resolve the separate course package for starter material and verifier commands.

## GOAL
Apply the agreed decision and restrictions in docs/BRIEF.md for Type 14.

Implement typed XYZ metres, the card’s 3D geometry operation and a consequence measured from that model.
For axis-aligned core geometry, intersect common X and Y intervals. A positive area is a conflict. Contact along a boundary alone is zero-area overlap. Model invariant: Positive-area intersection is a conflict; edge contact alone is not a blocked route.

## PREFLIGHT
Identify the current phase and preceding observed gate. State which input changes, which variant stays fixed and what remains unresolved. For a real-site claim trace the exact rule or input. Use the documented teaching basis when the exercise permits it.

## FOLDER CONTRACT
- `src/`
- `tests/`
- Update only the current working records in context/, docs/TEAM.md and prompts/PROMPTS.md. Put new observations in this phase’s docs/evidence file. Leave original authorship, reference files and earlier observations untouched. The release receipt is P13 work.

## CONSTRAINTS
Keep measured facts distinct from classroom assumptions. Use canonical metres for geometry. Do not improvise missing site evidence or claim results from the sample screen. Preserve independent variants and report the affected state.

## IMPLEMENTATION SEQUENCE
1. Implement the type rule with typed units, stable identifiers and an explicit evaluated result. When measurement cannot support a number, propagate the reason rather than rounding it away.
2. Connect the result to this measured model invariant: Positive-area intersection is a conflict; edge contact alone is not a blocked route.
3. Guard the stress case without hiding the affected state: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry. Site decision for Event deck and clear circulation route: Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses.
4. Build and validate the deterministic Rust geometry. Separate design parameters, derived XYZ mesh and evaluator. Use a local origin, explicit tolerance and stable IDs. Build a stepped or flat public-ground model with movable event decks, walking bands and trees. Intersect deck footprint and walking band on the same datum.
5. Validate the editable record, derive metric XYZ, then evaluate one number from the derived geometry. Keep unit conversion at input and display boundaries. Refuse inadmissible parameters before replacing the valid state. Name and use one tolerance consistently.
6. Run the K1, exact-boundary, just-beyond and unchanged-variant tests. Show which ID produced the result. Check mesh face indices, non-finite values and a geometrically degenerate input.
7. Compare the actual git diff to the folder contract. Review the fixture with the partner who did not write it. Repeat any earlier gate affected by this change.

## QUALITY INVARIANT
A displayed check comes from the accepted Rust geometry and never from static template text.

## OBSERVED EVIDENCE
Run K1 and the authored perturbation; record affected ID, units and tolerance. Preserve the comparison state.
**Evidence location.** src/ and docs/evidence/P04_geometry.md. Record the pre-state, input with unit, actual result and command or edited control. Add variant and object IDs where the gate involves geometry.

**Type-specific live probe.** Move the patch lower edge from Y 19 m to Y 27 m. The overlapping area falls from 144 m² to zero. Expected teaching check: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.

**Boundary and fall-through.** Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message. Keep your independently authored case in docs/HANDCHECK.md.

## DONE WHEN
Reference and student checks pass. Invalid data cannot silently be committed.

## BEFORE YOU STOP
Show the exact command or action, observed result, paths touched and the unresolved limit. Use PASS only for an observed check, NOT_RUN for an unrun one, or BLOCKED for a failed prerequisite. Keep each real evidence file in docs/evidence; the release receipt binds hashes after the work is verified. Keep the test expectation unchanged unless the pair documents and rederives a correction. Let the human reviewer decide the next phase.
