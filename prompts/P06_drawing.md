# P06 · Draw what the model knows · Type 14

**P00 phase draft.** Both partners review this file against docs/BRIEF.md before the driver runs it.

## ROLE
A Rust design-studio collaborator working on one bounded phase of Square Layout Studio.

## READ FIRST
- the geometry API and current view functions.
- AGENTS.md, context/ANTI_AMNESIA.md, context/PLAN.md and the last observed entry in prompts/PROMPTS.md.
- docs/BRIEF.md for the approved student decisions and docs/SPEC.md for the Type 14 specification.
- reference/acceptance/type_14.json and reference/exchange_samples/type_14.json for teaching controls. Use reference/project_format.md for state and export lineage.
- For site-dependent work read docs/site/site.json if it exists. P02 creates it from reference/quality/site.template.json. Resolve the separate course package for starter material and verifier commands.

## GOAL
Apply the agreed decision and restrictions in docs/BRIEF.md for Type 14.

Draw one orbitable 3D view plus plan and a measured technical cut or profile. Derive them from the same model.
Render the path, activity area, seats and conflict hatch from the same site model. Keep the preview layers legible: Through-route, Activity patch, Seating and trees.

## PREFLIGHT
Identify the current phase and preceding observed gate. State which input changes, which variant stays fixed and what remains unresolved. For a real-site claim trace the exact rule or input. Use the documented teaching basis when the exercise permits it.

## FOLDER CONTRACT
- `src/`
- `web/`
- `docs/screenshots/`
- Update only the current working records in context/, docs/TEAM.md and prompts/PROMPTS.md. Put new observations in this phase’s docs/evidence file. Leave original authorship, reference files and earlier observations untouched. The release receipt is P13 work.

## CONSTRAINTS
Keep measured facts distinct from classroom assumptions. Use canonical metres for geometry. Do not improvise missing site evidence or claim results from the sample screen. Preserve independent variants and report the affected state.

## IMPLEMENTATION SEQUENCE
1. Work from the same accepted XYZ model in orbit, plan and the diagnostic cut. Fit the base once and annotate scale, north convention, selected state and known dataset limits.
2. Connect the result to this measured model invariant: Positive-area intersection is a conflict; edge contact alone is not a blocked route.
3. Guard the stress case without hiding the affected state: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry. Site decision for Event deck and clear circulation route: Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses.
4. Fit both alternatives with one orthographic camera. Show the plan cut line and a dimensioned section or profile derived from the same XYZ geometry. Required print views: Two square axonometrics and one measured circulation plan or section with event deck and preserved path.
5. Fit a single orthographic frame for A and B. Derive plan and the diagnostic section, profile or elevation from the selected Rust geometry. Mark section trace, datum, direction, unit, scale and variant.
6. Make the named geometry edit and find the same object in orbit, plan and diagnostic view. Independently remeasure one distance and inspect a label near the edge of the frame.
7. Compare the actual git diff to the folder contract. Review the fixture with the partner who did not write it. Repeat any earlier gate affected by this change.

## QUALITY INVARIANT
The frame, invariant quantities and active alternative survive a tab change. Warnings never depend solely on colour.

## OBSERVED EVIDENCE
Change a dimension and inspect the same object in each view. Inspect overlap, label readability and selection focus.
**Evidence location.** docs/screenshots/ and docs/evidence/P06_drawing.md. Record the pre-state, input with unit, actual result and command or edited control. Add variant and object IDs where the gate involves geometry.

**Type-specific live probe.** Move the patch lower edge from Y 19 m to Y 27 m. The overlapping area falls from 144 m² to zero. Expected teaching check: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.

**Boundary and fall-through.** Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message. Keep your independently authored case in docs/HANDCHECK.md.

## DONE WHEN
A physical edit updates geometry, labels and cut. Compare two alternatives with the same datum and camera.

## BEFORE YOU STOP
Show the exact command or action, observed result, paths touched and the unresolved limit. Use PASS only for an observed check, NOT_RUN for an unrun one, or BLOCKED for a failed prerequisite. Keep each real evidence file in docs/evidence; the release receipt binds hashes after the work is verified. Treat an inconsistent dimension as a model/view defect, even if the rendering looks good. Let the human reviewer decide the next phase.
