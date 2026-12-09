# Phase plan

Current phase: **P13**, classroom package prepared. Current prompt: [P13_package.md](../prompts/P13_package.md). Structure and drawing preflight passed. Real-site release is blocked.
P00 authorship commit: 0b79537d1ebbba26b19aeea4de36c9c3addaec65. P00 documents created from the pair's approved interview.

The team designing a temporary exhibition for Anıtkabir Ceremonial Plaza compares a center and an edge placement of the same deck, preferring the one that occupies less of the walking band between two entrances.

## Phase gates

| Phase | Prompt | Result |
| --- | --- | --- |
| P01 | [prompts/P01_context.md](../prompts/P01_context.md) | Starter checks observed; Type 14 live test pending |
| P02 | [prompts/P02_plan.md](../prompts/P02_plan.md) | In progress; site and independent hand checks pending |
| P03 | [prompts/P03_tests.md](../prompts/P03_tests.md) | Contract tests run; implementation and fixture review pending |
| P04 | [prompts/P04_geometry.md](../prompts/P04_geometry.md) | Partial geometry implemented; remaining checks pending |
| P05 | [prompts/P05_editor.md](../prompts/P05_editor.md) | Browser checks passed; pair reports review complete |
| P06 | [prompts/P06_drawing.md](../prompts/P06_drawing.md) | Teaching drawings, live K1 and A3 print checks passed; partner review pending |
| P07 | [prompts/P07_instruments.md](../prompts/P07_instruments.md) | Edit, check, comparison and checkpoint verified; navigator and partner review pending |
| P08 | [prompts/P08_exchange.md](../prompts/P08_exchange.md) | Project round-trip and Rust exports verified; partner review pending |
| P09 | [prompts/P09_signature.md](../prompts/P09_signature.md) | SKIPPED; core regression passed |
| P10 | [prompts/P10_harden.md](../prompts/P10_harden.md) | Four Cargo gates, release browser probes and all six captures verified; partner review pending |
| P11 | [prompts/P11_coldstart.md](../prompts/P11_coldstart.md) | Technical checks PASS; partner repeat and 40 mm physical measurement reported |
| P12 | [prompts/P12_audit.md](../prompts/P12_audit.md) | Technical audit passed; Asude K. Çoban selected cases and reported review sufficient; real-site release BLOCKED |
| P13 | [prompts/P13_package.md](../prompts/P13_package.md) | Board and B package verified structurally; official release BLOCKED by unresolved site assumptions |

At each gate record actual commands and evidence. Update the next prompt only after peer review. P09 may be explicitly SKIPPED.

## P01 observed results and open checks

- The generic starter editor opened at http://127.0.0.1:7431/; `cargo fmt --check` passed and `cargo test --locked` passed 11 tests.
- The A and B alternatives were edited separately, and the initial image was saved as [P01_first_render.png](../docs/evidence/P01_first_render.png). See [P01_smoke.md](../docs/evidence/P01_smoke.md) for the observed values and limitations.
- Asude reports reviewing P01 on the same computer previously used by Selin. The project-specific Type 14 K1 live test is NOT_RUN; the generic starter does not yet implement the project's event-deck and walking-band geometry. P01 remains open for unrun checks.

## Decisions to carry forward

- Site and scope: ANK-ANITKABIR-TOREN, Anıtkabir Ceremonial Plaza, Ankara. Named contact authority: Anıtkabir Komutanlığı. Online access to published measurements; on-site measurements, special site access and measurement permission pending. Rim step, grade, crossfall, route width and headroom measurements pending.
- Matched comparison: Existing: 129.00 x 84.25 m plaza without deck; A: deck near center; B: same deck at edge. Select Lion Road entrance and flagpole-side stairs, with a walking band between them. Hold deck dimensions and height, site boundary, entrances, band route and width, scale, frame and view fixed. Compare deck-band overlap in m²; Existing=0 m². Exact entrance pair and route width and alignment await site verification.
- The full setup decisions are in [docs/BRIEF.md](../docs/BRIEF.md).

## P02 progress

- A source dossier, conceptual Existing/A/B comparison and hand-check record are drafted. A QGIS screenshot and exploratory arithmetic are recorded in [P02_site.md](../docs/evidence/P02_site.md); this is not a verified surveyed base.
- The students accept the officially published 129.00 × 84.25 m as the project dimensions; satellite-image corner selections remain approximate.
- Site preflight remains BLOCKED on unresolved release-critical site assumptions; the approximate teaching model is not a surveyed base. Source rights, registered geometry, access and site measurements remain unresolved. The Type 14 live test and independent AutoCAD boundary check remain NOT_RUN.

## P03 progress

- At P03, four Type 14 contract tests compiled and failed at the `NotImplemented` seam; the 11 generic starter tests passed. Details and the Windows executable lock workaround are in [P03_tests.md](../docs/evidence/P03_tests.md).
- P03 fixture review remains pending. P04 results are recorded below.

## P04 progress

- The teaching geometry seam produces deck mesh and route overlap; site-boundary drafts and stable deck IDs are supported. Eleven starter and six Type 14 tests pass. See [P04_geometry.md](../docs/evidence/P04_geometry.md).
- The updated local teaching UI responds on port 7434; schematic ground, band, trees, deck and a section with two illustrative endpoints are supplied, but visual interaction was not verified. A verified section with two entrances and partner review remain pending. The previous running starter is unchanged.

## P05 progress

- Teaching editor adds route controls, selection IDs, intersection hatching, cancel and one-step undo. The Rust API supplies the intersection rectangle. Automated tests, HTTP checks and recorded browser checks passed. The pair reports completing its review. The release site preflight remains BLOCKED. See [P05_editor.md](../docs/evidence/P05_editor.md).

## P06 progress

- Type 14 now shows a measured circulation plan, an orbitable orthographic view, a matched square A/B comparison, and a route-centreline section prepared from the Rust deck mesh. Live K1, camera sharing and section updates were observed. See [P06_drawing.md](../docs/evidence/P06_drawing.md).

## P07 progress

- Rust checks the matched central and edge placements and their freeze eligibility. The browser checkpoint restores both alternatives, selection and camera after reload. The teaching recommendation is recorded in [DECISION.md](../docs/DECISION.md). See [P07 evidence](../docs/evidence/P07_review.md).

## P08 progress

- Portable Type 14 project, selected XYZ, K1 exchange and two-sheet A3 atlas produced and checked. Browser verified atomic refusal and the agreed invalid-width save/reopen scenario. See [P08 evidence](../docs/evidence/P08_roundtrip.md).
