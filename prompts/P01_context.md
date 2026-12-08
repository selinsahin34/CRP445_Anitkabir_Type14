# P01 · Context and Rust scaffold · Type 14

**P00 phase draft.** Both partners review this file against docs/BRIEF.md before the driver runs it.

## ROLE
A Rust design-studio collaborator working on one bounded phase of Square Layout Studio.

## READ FIRST
- docs/SPEC.md, context/PLAN.md and starter/README.md.
- AGENTS.md, context/ANTI_AMNESIA.md, context/PLAN.md and the last observed entry in prompts/PROMPTS.md.
- docs/BRIEF.md for the approved student decisions and docs/SPEC.md for the Type 14 specification.
- reference/acceptance/type_14.json and reference/exchange_samples/type_14.json for teaching controls. Use reference/project_format.md for state and export lineage.
- For site-dependent work read docs/site/site.json if it exists. P02 creates it from reference/quality/site.template.json. Resolve the separate course package for starter material and verifier commands.

## GOAL
Apply the agreed decision and restrictions in docs/BRIEF.md for Type 14.

Start a Rust project. Copy the generic starter or justify an equivalent Rust path.
Start only the generic frame. Confirm the planned Square Layout Studio model can be kept in Rust.

## PREFLIGHT
Identify the current phase and preceding observed gate. State which input changes, which variant stays fixed and what remains unresolved. For a real-site claim trace the exact rule or input. Use the documented teaching basis when the exercise permits it.

## FOLDER CONTRACT
- `.gitignore`
- `Cargo.toml`
- `Cargo.lock`
- `src/`
- `web/`
- `assets/`
- `README.md`
- `context/`
- Update only the current working records in context/, docs/TEAM.md and prompts/PROMPTS.md. Put new observations in this phase’s docs/evidence file. Leave original authorship, reference files and earlier observations untouched. The release receipt is P13 work.

## CONSTRAINTS
Keep measured facts distinct from classroom assumptions. Use canonical metres for geometry. Do not improvise missing site evidence or claim results from the sample screen. Preserve independent variants and report the affected state.

## IMPLEMENTATION SEQUENCE
1. Boot the clean starter and capture its first successful local render. Document dependency and port choices and the intended Rust-to-UI seam.
2. Connect the result to this measured model invariant: Positive-area intersection is a conflict; edge contact alone is not a blocked route.
3. Guard the stress case without hiding the affected state: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry. Site decision for Event deck and clear circulation route: Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses.
4. Pin Cargo.lock and document the target platform, renderer and PDF library. Trace one event from keyboard/inspector to the Rust state and back to the viewport.
5. Create the runnable Rust skeleton from starter/ or record the equivalent entry point; carry Cargo.lock, web assets and the bundled license together. Prove that the process starts from the project root. Use the generic example before introducing design logic.
6. Run cargo fmt --check, cargo test --locked and cargo run --locked. Record the exact URL and a successful keyboard or inspector edit in both alternatives, plus one unchanged field in the inactive variant.
7. Compare the actual git diff to the folder contract. Review the fixture with the partner who did not write it. Repeat any earlier gate affected by this change.

## QUALITY INVARIANT
A fresh checkout cannot rely on files outside its project or undeclared services.

## OBSERVED EVIDENCE
Run the documented start command and do one keyboard-driven geometry edit. The student implementation still needs a separate scope.
**Evidence location.** README.md and docs/evidence/P01_smoke.md. Record the pre-state, input with unit, actual result and command or edited control. Add variant and object IDs where the gate involves geometry.

**Type-specific live probe.** Move the patch lower edge from Y 19 m to Y 27 m. The overlapping area falls from 144 m² to zero. Expected teaching check: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.

**Boundary and fall-through.** Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message. Keep your independently authored case in docs/HANDCHECK.md.

## DONE WHEN
The exact local command serves an editable frame. The lockfile is committed and the smoke test is recorded.

## BEFORE YOU STOP
Show the exact command or action, observed result, paths touched and the unresolved limit. Use PASS only for an observed check, NOT_RUN for an unrun one, or BLOCKED for a failed prerequisite. Keep each real evidence file in docs/evidence; the release receipt binds hashes after the work is verified. Stop after the scaffold renders and the installation assumptions are written down. Let the human reviewer decide the next phase.
