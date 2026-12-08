# P08 · Projects, exchange and drawing export · Type 14

**P00 phase draft.** Both partners review this file against docs/BRIEF.md before the driver runs it.

## ROLE
A Rust design-studio collaborator working on one bounded phase of Square Layout Studio.

## READ FIRST
- reference/project_format.md, reference/contract.json and src/.
- AGENTS.md, context/ANTI_AMNESIA.md, context/PLAN.md and the last observed entry in prompts/PROMPTS.md.
- docs/BRIEF.md for the approved student decisions and docs/SPEC.md for the Type 14 specification.
- reference/acceptance/type_14.json and reference/exchange_samples/type_14.json for teaching controls. Use reference/project_format.md for state and export lineage.
- For site-dependent work read docs/site/site.json if it exists. P02 creates it from reference/quality/site.template.json. Resolve the separate course package for starter material and verifier commands.

## GOAL
Apply the agreed decision and restrictions in docs/BRIEF.md for Type 14.

Round-trip both variants. Export selected XYZ, a two-sheet A3 vector PDF and the K1 quantity from Rust.
Round-trip both design states and export square.event_overlap_m2 = 144 m2 for K1.

## PREFLIGHT
Identify the current phase and preceding observed gate. State which input changes, which variant stays fixed and what remains unresolved. For a real-site claim trace the exact rule or input. Use the documented teaching basis when the exercise permits it.

## FOLDER CONTRACT
- `src/`
- `web/`
- `tests/`
- `docs/exports/`
- `docs/SPEC.md`
- Update only the current working records in context/, docs/TEAM.md and prompts/PROMPTS.md. Put new observations in this phase’s docs/evidence file. Leave original authorship, reference files and earlier observations untouched. The release receipt is P13 work.

## CONSTRAINTS
Keep measured facts distinct from classroom assumptions. Use canonical metres for geometry. Do not improvise missing site evidence or claim results from the sample screen. Preserve independent variants and report the affected state.

## IMPLEMENTATION SEQUENCE
1. Round-trip both alternatives and reject malformed, unsupported or wrong-unit import atomically. Export selected XYZ, the two-sheet A3 PDF and K1 exchange from accepted Rust state.
2. Connect the result to this measured model invariant: Positive-area intersection is a conflict; edge contact alone is not a blocked route.
3. Guard the stress case without hiding the affected state: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry. Site decision for Event deck and clear circulation route: Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses.
4. Round-trip XYZ parameters and stable IDs. Export model_3d.json and the two-sheet A3 drawing.pdf from accepted Rust state. Compose the type-specific second view: Two square axonometrics and one measured circulation plan or section with event deck and preserved path.
5. Version the project JSON. Validate or migrate on a temporary value first. Serialize both alternatives with stable IDs. Export the K1 exchange, accepted XYZ and two A3 vector sheets from the chosen state.
6. Reopen in a fresh session, verify both IDs and remeasure a dimension on sheet 2. Refuse one bad import and prove the old project persists. Compare bar geometry, scale, variant and XYZ Z range.
7. Compare the actual git diff to the folder contract. Review the fixture with the partner who did not write it. Repeat any earlier gate affected by this change.

## QUALITY INVARIANT
The export must track the identified version and selected alternative. An unaccepted number cannot appear as a valid board annotation.

## OBSERVED EVIDENCE
Reopen in a fresh session, remeasure one dimension, edit A and confirm B. Switch to a different state and measure the changed dimension in the new PDF and compare the selected XYZ and labels.
**Evidence location.** docs/exports/ and docs/evidence/P08_roundtrip.md. Record the pre-state, input with unit, actual result and command or edited control. Add variant and object IDs where the gate involves geometry.

**Type-specific live probe.** Move the patch lower edge from Y 19 m to Y 27 m. The overlapping area falls from 144 m² to zero. Expected teaching check: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.

**Boundary and fall-through.** Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message. Keep your independently authored case in docs/HANDCHECK.md.

## DONE WHEN
Bad import preserves the project. Open the new PDF, measure the bar and match the selected mesh and labels.

## BEFORE YOU STOP
Show the exact command or action, observed result, paths touched and the unresolved limit. Use PASS only for an observed check, NOT_RUN for an unrun one, or BLOCKED for a failed prerequisite. Keep each real evidence file in docs/evidence; the release receipt binds hashes after the work is verified. Keep the studio board separate and the teaching exchange outside measured claims. Let the human reviewer decide the next phase.
