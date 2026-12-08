# P12 · Independent review · Type 14

**P00 phase draft.** Both partners review this file against docs/BRIEF.md before the driver runs it.

## ROLE
A Rust design-studio collaborator working on one bounded phase of Square Layout Studio.

## READ FIRST
- the frozen comparison, K1 evidence and decision note.
- AGENTS.md, context/ANTI_AMNESIA.md, context/PLAN.md and the last observed entry in prompts/PROMPTS.md.
- docs/BRIEF.md for the approved student decisions and docs/SPEC.md for the Type 14 specification.
- reference/acceptance/type_14.json and reference/exchange_samples/type_14.json for teaching controls. Use reference/project_format.md for state and export lineage.
- For site-dependent work read docs/site/site.json if it exists. P02 creates it from reference/quality/site.template.json. Resolve the separate course package for starter material and verifier commands.

## GOAL
Apply the agreed decision and restrictions in docs/BRIEF.md for Type 14.

Ask a peer or independent reviewer to challenge one number, one design claim and one workflow.
Challenge the Design Check and the stated model limit: Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message.

## PREFLIGHT
Identify the current phase and preceding observed gate. State which input changes, which variant stays fixed and what remains unresolved. For a real-site claim trace the exact rule or input. Use the documented teaching basis when the exercise permits it.

## FOLDER CONTRACT
- `src/`
- `web/`
- `tests/`
- `docs/AUDIT.md`
- `docs/DECISION.md`
- `docs/screenshots/`
- `docs/exports/`
- Update only the current working records in context/, docs/TEAM.md and prompts/PROMPTS.md. Put new observations in this phase’s docs/evidence file. Leave original authorship, reference files and earlier observations untouched. The release receipt is P13 work.

## CONSTRAINTS
Keep measured facts distinct from classroom assumptions. Use canonical metres for geometry. Do not improvise missing site evidence or claim results from the sample screen. Preserve independent variants and report the affected state.

## IMPLEMENTATION SEQUENCE
1. Use a reviewer-selected edit and a blind negative. Audit the provenance, assumptions and what the board still cannot establish.
2. Connect the result to this measured model invariant: Positive-area intersection is a conflict; edge contact alone is not a blocked route.
3. Guard the stress case without hiding the affected state: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry. Site decision for Event deck and clear circulation route: Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses.
4. Have the reviewer choose the dimension or critical interface. Re-measure it after changing a 3D parameter and check sheet 2 versus the editor. Technical probe: The reference 24 by 10 m patch overlapping Y 21-27 m produces 144 m² conflict. Moving to edge contact must remove positive overlap and redraw the route.
5. Invite a reviewer to choose the spatial perturbation and one blind negative. Trace one site rule to the named source and scope. Separate calculation findings from design claims and list what the model cannot establish.
6. Start from the frozen comparison, reproduce one label independently, then toggle the selected variant and confirm the atlas. Name the peer who witnessed the checks.
7. Compare the actual git diff to the folder contract. Review the fixture with the partner who did not write it. Repeat any earlier gate affected by this change.

## QUALITY INVARIANT
A model can pass code gates while its urban design claim fails. Review the design fit and scope separately.

## OBSERVED EVIDENCE
Record named human review and what changed. Hold the release when an important real-world assumption remains unsupported.
**Evidence location.** docs/AUDIT.md and docs/evidence/P12_review.md. Record the pre-state, input with unit, actual result and command or edited control. Add variant and object IDs where the gate involves geometry.

**Type-specific live probe.** Move the patch lower edge from Y 19 m to Y 27 m. The overlapping area falls from 144 m² to zero. Expected teaching check: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.

**Boundary and fall-through.** Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message. Keep your independently authored case in docs/HANDCHECK.md.

## DONE WHEN
Separate observations from repairs; rerun the affected gate and note one genuine remaining model limit.

## BEFORE YOU STOP
Show the exact command or action, observed result, paths touched and the unresolved limit. Use PASS only for an observed check, NOT_RUN for an unrun one, or BLOCKED for a failed prerequisite. Keep each real evidence file in docs/evidence; the release receipt binds hashes after the work is verified. Record the open issue or fresh evidence after a bounded repair. Let the human reviewer decide the next phase.
