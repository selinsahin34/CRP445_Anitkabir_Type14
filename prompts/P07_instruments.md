# P07 · The four studio instruments · Type 14

**P00 phase draft.** Both partners review this file against docs/BRIEF.md before the driver runs it.

## ROLE
A Rust design-studio collaborator working on one bounded phase of Square Layout Studio.

## READ FIRST
- the type card, docs/DECISION.md if present, and test run output.
- AGENTS.md, context/ANTI_AMNESIA.md, context/PLAN.md and the last observed entry in prompts/PROMPTS.md.
- docs/BRIEF.md for the approved student decisions and docs/SPEC.md for the Type 14 specification.
- reference/acceptance/type_14.json and reference/exchange_samples/type_14.json for teaching controls. Use reference/project_format.md for state and export lineage.
- For site-dependent work read docs/site/site.json if it exists. P02 creates it from reference/quality/site.template.json. Resolve the separate course package for starter material and verifier commands.

## GOAL
Apply the agreed decision and restrictions in docs/BRIEF.md for Type 14.

Implement Edit, Check, Compare and Carry in the same project flow. Document a consequential revision.
Compare a central and an edge venue. Show circulation to two entrances, and explain the trade-off in placing the activity.

## PREFLIGHT
Identify the current phase and preceding observed gate. State which input changes, which variant stays fixed and what remains unresolved. For a real-site claim trace the exact rule or input. Use the documented teaching basis when the exercise permits it.

## FOLDER CONTRACT
- `src/`
- `web/`
- `tests/`
- `docs/DECISION.md`
- `docs/screenshots/`
- Update only the current working records in context/, docs/TEAM.md and prompts/PROMPTS.md. Put new observations in this phase’s docs/evidence file. Leave original authorship, reference files and earlier observations untouched. The release receipt is P13 work.

## CONSTRAINTS
Keep measured facts distinct from classroom assumptions. Use canonical metres for geometry. Do not improvise missing site evidence or claim results from the sample screen. Preserve independent variants and report the affected state.

## IMPLEMENTATION SEQUENCE
1. Compare two plausible interventions on the same measured site. Show who benefits, which constraint shifts, what is lost and why this pair chooses the revision.
2. Connect the result to this measured model invariant: Positive-area intersection is a conflict; edge contact alone is not a blocked route.
3. Guard the stress case without hiding the affected state: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry. Site decision for Event deck and clear circulation route: Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses.
4. Save two genuine 3D design options on the same dated site. Hold the datum, camera and a site constraint fixed. Record one metric plus the spatial consequence of the change.
5. Shape two credible site alternatives. Keep the stated invariant and compare one paired result under the same frame. Record the alternative you defend, who benefits and one trade-off. Have the navigator choose an unexpected edit.
6. Edit A, freeze or reopen, switch to B and show B is unchanged. Compare the site consequence using the selected view and measure. If the invariant changes, explain the cause.
7. Compare the actual git diff to the folder contract. Review the fixture with the partner who did not write it. Repeat any earlier gate affected by this change.

## QUALITY INVARIANT
An alternative does not count when only the palette changes. Declare what stays fixed and what the design deliberately gives up.

## OBSERVED EVIDENCE
Use the type-specific jury move on an unprepared variant and show a consequential difference in editable geometry.
**Evidence location.** docs/DECISION.md and docs/evidence/P07_review.md. Record the pre-state, input with unit, actual result and command or edited control. Add variant and object IDs where the gate involves geometry.

**Type-specific live probe.** Move the patch lower edge from Y 19 m to Y 27 m. The overlapping area falls from 144 m² to zero. Expected teaching check: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.

**Boundary and fall-through.** Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message. Keep your independently authored case in docs/HANDCHECK.md.

## DONE WHEN
Show a real edit and its live check, unchanged opposite alternative, and repeatable selected state.

## BEFORE YOU STOP
Show the exact command or action, observed result, paths touched and the unresolved limit. Use PASS only for an observed check, NOT_RUN for an unrun one, or BLOCKED for a failed prerequisite. Keep each real evidence file in docs/evidence; the release receipt binds hashes after the work is verified. Document the decision before adding an optional signature. Let the human reviewer decide the next phase.
