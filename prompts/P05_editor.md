# P05 · An editor with a focus · Type 14

**P00 phase draft.** Both partners review this file against docs/BRIEF.md before the driver runs it.

## ROLE
A Rust design-studio collaborator working on one bounded phase of Square Layout Studio.

## READ FIRST
- src/, the type's interaction specification and docs/SPEC.md.
- AGENTS.md, context/ANTI_AMNESIA.md, context/PLAN.md and the last observed entry in prompts/PROMPTS.md.
- docs/BRIEF.md for the approved student decisions and docs/SPEC.md for the Type 14 specification.
- reference/acceptance/type_14.json and reference/exchange_samples/type_14.json for teaching controls. Use reference/project_format.md for state and export lineage.
- For site-dependent work read docs/site/site.json if it exists. P02 creates it from reference/quality/site.template.json. Resolve the separate course package for starter material and verifier commands.

## GOAL
Apply the agreed decision and restrictions in docs/BRIEF.md for Type 14.

Expose a 3D-producing edit, selected ID, unit-labelled inspector, recovery and a keyboard path.
Move a measured event patch and adjust the cross-square route; show the polygon of encroachment. Expose these representative controls: Square=72 × 48 m, Route span=Y 21–27 m, Event patch=24 × 10 m.

## PREFLIGHT
Identify the current phase and preceding observed gate. State which input changes, which variant stays fixed and what remains unresolved. For a real-site claim trace the exact rule or input. Use the documented teaching basis when the exercise permits it.

## FOLDER CONTRACT
- `src/`
- `web/`
- Update only the current working records in context/, docs/TEAM.md and prompts/PROMPTS.md. Put new observations in this phase’s docs/evidence file. Leave original authorship, reference files and earlier observations untouched. The release receipt is P13 work.

## CONSTRAINTS
Keep measured facts distinct from classroom assumptions. Use canonical metres for geometry. Do not improvise missing site evidence or claim results from the sample screen. Preserve independent variants and report the affected state.

## IMPLEMENTATION SEQUENCE
1. Build a primary edit with clear selection, unit-labelled inputs, in-place refusal, cancellation or undo and keyboard equivalent. Use advisory draft warnings distinct from import errors.
2. Connect the result to this measured model invariant: Positive-area intersection is a conflict; edge contact alone is not a blocked route.
3. Guard the stress case without hiding the affected state: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry. Site decision for Event deck and clear circulation route: Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses.
4. Expose a Z-dependent edit in the keyboard-accessible inspector. Record before/after dimensions, affected ID, comparison variant and undo. Change an event deck height from +0.15 to +0.45 m and locate its changed access threshold in section while retaining the horizontal route conflict. The second door and unchanged ground datum stay visible.
5. Wire the primary control through selection, parsing, Rust validation, state update and inspector refresh. Label units and draft states. Include keyboard operation, a cancel or undo path and focused error text for the actual input.
6. Perform select, edit, reject, recover and repeat on desktop and a narrow viewport. Reproduce the same move without a pointer. Observe changes in object ID, geometry and check.
7. Compare the actual git diff to the folder contract. Review the fixture with the partner who did not write it. Repeat any earlier gate affected by this change.

## QUALITY INVARIANT
Select, edit, correct and export are separate states. A rejected edit keeps prior project data; a valid draft remains visible as a draft.

## OBSERVED EVIDENCE
Drive the actual user path at desktop and narrow widths. Test the keyboard edit and reveal the check beside the affected geometry.
**Evidence location.** src/, web/ and docs/evidence/P05_editor.md. Record the pre-state, input with unit, actual result and command or edited control. Add variant and object IDs where the gate involves geometry.

**Type-specific live probe.** Move the patch lower edge from Y 19 m to Y 27 m. The overlapping area falls from 144 m² to zero. Expected teaching check: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.

**Boundary and fall-through.** Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message. Keep your independently authored case in docs/HANDCHECK.md.

## DONE WHEN
A reviewer can reproduce the edit from a fresh project and identify the affected object.

## BEFORE YOU STOP
Show the exact command or action, observed result, paths touched and the unresolved limit. Use PASS only for an observed check, NOT_RUN for an unrun one, or BLOCKED for a failed prerequisite. Keep each real evidence file in docs/evidence; the release receipt binds hashes after the work is verified. Keep editor state, accepted design state and camera state independently legible. Let the human reviewer decide the next phase.
