# P02 · Site, intent and hand checks · Type 14

**P00 phase draft.** Both partners review this file against docs/BRIEF.md before the driver runs it.

## ROLE
A Rust design-studio collaborator working on one bounded phase of Square Layout Studio.

## READ FIRST
- the measured site base, docs/SPEC.md and the type's reference case.
- AGENTS.md, context/ANTI_AMNESIA.md, context/PLAN.md and the last observed entry in prompts/PROMPTS.md.
- docs/BRIEF.md for the approved student decisions and docs/SPEC.md for the Type 14 specification.
- reference/acceptance/type_14.json and reference/exchange_samples/type_14.json for teaching controls. Use reference/project_format.md for state and export lineage.
- For site-dependent work read docs/site/site.json if it exists. P02 creates it from reference/quality/site.template.json. Resolve the separate course package for starter material and verifier commands.

## GOAL
Apply the agreed decision and restrictions in docs/BRIEF.md for Type 14.

Draw existing, A and B on the same base. Write the model boundary, invariant and both own cases.
Record the scale anchor and measured site. Open quality/TURKIYE_SOURCES.md and trace public-access for Event deck and clear circulation route. Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses. Keep entry pair and overall square equal. Compare central versus edge programming and document the pedestrian trade-off.

## PREFLIGHT
Identify the current phase and preceding observed gate. State which input changes, which variant stays fixed and what remains unresolved. For a real-site claim trace the exact rule or input. Use the documented teaching basis when the exercise permits it.

## FOLDER CONTRACT
- `docs/SPEC.md`
- `docs/HANDCHECK.md`
- `docs/site/`
- `context/`
- `tests/fixtures/`
- Update only the current working records in context/, docs/TEAM.md and prompts/PROMPTS.md. Put new observations in this phase’s docs/evidence file. Leave original authorship, reference files and earlier observations untouched. The release receipt is P13 work.

## CONSTRAINTS
Keep measured facts distinct from classroom assumptions. Use canonical metres for geometry. Do not improvise missing site evidence or claim results from the sample screen. Preserve independent variants and report the affected state.

## IMPLEMENTATION SEQUENCE
1. Create the field dossier and site gate first. Include source rights, calibration anchor, independent measured segment, relative XYZ convention and vertical datum, tolerance justification and one urban design question.
2. Connect the result to this measured model invariant: Positive-area intersection is a conflict; edge contact alone is not a blocked route.
3. Guard the stress case without hiding the affected state: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry. Site decision for Event deck and clear circulation route: Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses.
4. Record XYZ axes, north and Z datum. Sketch and name the object ID, edit parameter, expected 3D consequence and selected section. Planned operation: Build a stepped or flat public-ground model with movable event decks, walking bands and trees. Intersect deck footprint and walking band on the same datum.
5. Sketch Existing, A and B over one registered extent. Record known versus modelled values for an independent segment. Link source files by hash; list the unverified rules as open evidence. Both partners author their hand-check calculations separately.
6. Run the site preflight against your dossier. Check that moving the camera does not alter metre values. Explain the reference of every Z offset and label the fixed comparison quantity.
7. Compare the actual git diff to the folder contract. Review the fixture with the partner who did not write it. Repeat any earlier gate affected by this change.

## QUALITY INVARIANT
A teaching value cannot carry a measured claim. An unknown critical input blocks that claim.

## OBSERVED EVIDENCE
Run the site verifier. Change the independent segment only in a test fixture and demonstrate refusal when residual exceeds tolerance.
**Evidence location.** docs/site/site.json, docs/HANDCHECK.md and docs/evidence/P02_site.md. Record the pre-state, input with unit, actual result and command or edited control. Add variant and object IDs where the gate involves geometry.

**Type-specific live probe.** Move the patch lower edge from Y 19 m to Y 27 m. The overlapping area falls from 144 m² to zero. Expected teaching check: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.

**Boundary and fall-through.** Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message. Keep your independently authored case in docs/HANDCHECK.md.

## DONE WHEN
Both partners independently work K1. A reviewer can reproduce the scale anchor and the A/B comparison.

## BEFORE YOU STOP
Show the exact command or action, observed result, paths touched and the unresolved limit. Use PASS only for an observed check, NOT_RUN for an unrun one, or BLOCKED for a failed prerequisite. Keep each real evidence file in docs/evidence; the release receipt binds hashes after the work is verified. Keep the teaching fixture separate from measured inputs and leave missing facts unresolved. Let the human reviewer decide the next phase.
