# Prompt index and actual run log

| Phase | In-repository prompt | Result |
| --- | --- | --- |
| P00 | [P00_scaffold.md](P00_scaffold.md) | Scaffold created from the approved interview |
| P01 | [prompts/P01_context.md](P01_context.md) | NOT_RUN |
| P02 | [prompts/P02_plan.md](P02_plan.md) | In progress; site preflight BLOCKED |
| P03 | [prompts/P03_tests.md](P03_tests.md) | Contract tests run; implementation and review pending |
| P04 | [prompts/P04_geometry.md](P04_geometry.md) | Partial geometry implemented; remaining checks pending |
| P05 | [prompts/P05_editor.md](P05_editor.md) | Browser checks passed; pair reports review complete |
| P06 | [P06_drawing.md](P06_drawing.md) | Teaching drawings, live K1 and A3 print checks PASS; partner review pending |
| P07 | [P07_instruments.md](P07_instruments.md) | Browser and contract checks PASS; navigator and partner review pending |
| P08 | [P08_exchange.md](P08_exchange.md) | Portable project and Rust export checks PASS; partner review pending |
| P09 | [P09_signature.md](P09_signature.md) | SKIPPED; core regression PASS |
| P10 | [P10_harden.md](P10_harden.md) | Four Cargo gates, release browser probes and all six captures PASS; partner review pending |
| P11 | [P11_coldstart.md](P11_coldstart.md) | Technical replay PASS; shared-computer partner repeat and 40 mm physical print measurement reported |
| P12 | [P12_audit.md](P12_audit.md) | Technical audit passed; classroom reviewer sign-off reported |
| P13 | [P13_package.md](P13_package.md) | Classroom package prepared; structure and 3D/A3 PASS, release BLOCKED |

| Date | Phase | Driver and navigator | Tool/model | Command, result and evidence | Kept, rejected or deferred | Commit |
| --- | --- | --- | --- | --- | --- | --- |
| Setup run | P00 | Selin Şahin and Asude Kçoban; Selin drives first. Asude contribution: pending input from Asude. | ChatGPT and Codex in VS Code. | docs/BRIEF.md and P00_scaffold.md | Source code and gates deferred to their phases | Authorship 0b79537d1ebbba26b19aeea4de36c9c3addaec65 |
| 2026-12-09 | P01 | Selin drives; Asude reports reviewing on the same computer | ChatGPT and Codex in VS Code | `cargo fmt --check` PASS; `cargo test --locked` PASS (11 tests); `cargo run --locked` starts on localhost. A/B inspector edits and generic boundary checks observed. First render: docs/evidence/P01_first_render.png. Details: docs/evidence/P01_smoke.md. | Generic starter retained; project-specific K1 live probe pending | See Git history |
| 2026-12-09 | P02 | Selin drives; Asude contribution pending | ChatGPT and Codex in VS Code | Site dossier drafted; site preflight BLOCKED on missing grid north. See docs/evidence/P02_site.md. | Registered base, site access, independent controls and both partners' hand checks pending | Not committed |
| 2026-12-09 | P03 | Assistant prepares fixtures; partner review pending | ChatGPT and Codex in VS Code | `cargo test --locked` with separate target directory: 11 legacy tests PASS; four contract tests fail at NotImplemented. See docs/evidence/P03_tests.md. | Geometry, mesh and independent fixture review deferred | 9688c25 |
| 2026-12-09 | P04 | Assistant implements geometry; partner review pending | ChatGPT and Codex in VS Code | `cargo test --locked` PASS: 11 generic and 6 Type 14 tests. Type 14 endpoint checks PASS; browser interaction NOT_RUN. See docs/evidence/P04_geometry.md. | Full scene, section and visual UI verification pending | Not committed |

Before a phase, adapt its draft against docs/BRIEF.md and commit the pair's changes. Append real run results. The example outputs in the course pack are reading aids.

| 2026-12-09 | P05 | Assistant implements; partner review pending | Codex | cargo fmt --check and cargo test --locked PASS; HTTP K1 PASS; browser checks NOT_RUN. See docs/evidence/P05_editor.md. | Teaching edit retained; site and live UI verification pending | Uncommitted |

| 2026-12-09 | P05 | Codex live verification | Codex | `/type14` A / `event-a`: Y 19 → 27 m, overlap 144 → 0 m², undo restores 144 m² and plan hatch. [Evidence](../docs/evidence/P05_editor.md) | Remaining browser scenarios and partner review NOT_RUN | Working tree |

| 2026-12-09 | P05 | Codex browser verification | Codex | /type14: desktop and narrow browser checks observed for invalid width and recovery, A/B IDs, height and section, keyboard move and undo, and out-of-site draft. [Evidence](../docs/evidence/P05_editor.md) | Partner review NOT_RUN. Site preflight BLOCKED. | Working tree |

| 2026-12-09 | P05 | Selin Şahin and Asude Kçoban | Pair review reported in chat | The pair reports reviewing P05. [Evidence](../docs/evidence/P05_editor.md) | Site preflight BLOCKED. P06 NOT_RUN. | Working tree |

| 2026-12-09 | P05 | Codex closure review | Codex | cargo fmt --check, cargo test --locked (17 tests), git diff --check PASS. [Evidence](../docs/evidence/P05_editor.md) | Independent AutoCAD check and agreed rejection through save/reopen NOT_RUN. | No new commit |

| 2026-12-09 | P05 | Codex browser verification | Codex | A / event-a 8 m edge: contact and gap = 0.00 m², 0.05 m penetration = 0.40 m², width -1 m rejected and prior geometry retained. [Evidence](../docs/evidence/P05_editor.md) | AutoCAD and save/reopen NOT_RUN. | Working tree |

| 2026-12-09 | P06 | Codex implementation and browser verification | Codex | cargo fmt --check, cargo test --locked (17 tests), JavaScript syntax and live K1 at port 7436 PASS. [Evidence](../docs/evidence/P06_drawing.md) | Partner review, saved screenshots and print preview NOT_RUN. Site preflight BLOCKED. | Working tree |

| 2026-12-09 | P06 | Codex drawing and print verification | Codex | Chromium /type14 on port 7437: 24.00 m scale check, matched camera, variant isolation, K1, height, rejected width and draft warning PASS. Browser print generated two A3 landscape pages. [Evidence](../docs/evidence/P06_drawing.md) | Partner review NOT_RUN. Site preflight BLOCKED. | Working tree |

| 2026-12-09 | P07 | Codex implementation and Chromium verification | Codex | 18 Rust tests PASS. A/B overlap 144/0 m². Moving A to Y = 27 m ties at zero and leaves B unchanged. Freezing, reloading and restoring both states, selection and camera passed. [Decision](../docs/DECISION.md) · [Evidence](../docs/evidence/P07_review.md) | Navigator-selected edit and partner review NOT_RUN. Site preflight BLOCKED. | Working tree |

| 2026-12-09 | P08 | Codex API, Chromium and PDF verification | Codex | 20 Rust tests PASS. Both variants reopen, wrong-unit and malformed files refuse atomically, and the rejected width case preserves 0.40 m² on reopen. Rust outputs verified, including two A3 sheets and 40 mm bar. [Evidence](../docs/evidence/P08_roundtrip.md) | Partner review NOT_RUN. Release site preflight BLOCKED. | Working tree |

| 2026-12-09 | P08 | Codex final lineage check | Codex | Port 7440: A/B project schema and variant matched PDF and XYZ, 40 mm scale bar verified, draft reopened and both accepted exports refused. 20 tests PASS. [Evidence](../docs/evidence/P08_roundtrip.md) | Partner review NOT_RUN. Site preflight BLOCKED. | Working tree |

| 2026-12-09 | P09 | Codex decision and core regression | Codex | 20 Rust tests PASS. K1 move, isolated B, invalid width and unit rejection, round-trip, selected XYZ and two-page atlas verified again. [Evidence](../docs/evidence/P09_signature.md) | Optional service-route extension SKIPPED. Site preflight BLOCKED. | Working tree |

| 2026-12-09 | P10 | Codex release hardening | Codex | All four Cargo gates PASS (21 tests). Release browser verified malformed imports, blank input, narrow keyboard K1, 1 mm draft and undo, stale drawing warning, process restart and project reopen. Current A3 vector checks PASS. [Evidence](../docs/evidence/P10_checks.md) | Existing capture, partner review and physical print NOT_RUN. Site preflight remains open. | Working tree |

| 2026-12-09 | P10 | Codex Existing baseline follow-up | Codex | Read-only K1 Existing plan and all six screenshot slots observed. A band edit left Existing unchanged. Repeated 21 tests, fmt, Clippy, release build and browser probes PASS. [Evidence](../docs/evidence/P10_checks.md) | Partner review NOT_RUN. Site preflight BLOCKED. | Working tree |

| 2026-12-09 | P11 | Codex clean-checkout replay | Codex | P10 commit 1d6a8a4. Isolated fetch recovered after registry block. Corrected the README entry to /type14. 21 tests, K1 and route edits, height, reopen and A3/XYZ checks PASS. [Evidence](../docs/evidence/P11_coldstart.md) | Independent partner and physical A3 measurement NOT_RUN. Site preflight BLOCKED. | Working tree |

| 2026-12-09 | P12 | Codex technical pre-audit | Codex | 3.00 m² perturbation and zero-area edge verified. A/B selected PDF and XYZ dimensions matched. Malformed input and draft export refusal verified. [Audit](../docs/AUDIT.md) · [Evidence](../docs/evidence/P12_review.md) | Named reviewer NOT_RUN; real-site release BLOCKED. | Working tree |

| 2026-12-09 | P11 | Other team member | Participant report in chat | The other team member reports repeating the P11 workflow. [Evidence](../docs/evidence/P11_coldstart.md) | Physical A3 measurement NOT_RUN. | Working tree |

| 2026-12-09 | P11 | Other team member | Team report in chat | The team confirmed the other member completed the workflow on the shared computer and reported instructor approval for shared use. Codex rechecked the 40 mm digital PDF bar. [Evidence](../docs/evidence/P11_coldstart.md) | Physical A3 reading NOT_RUN. | Working tree |

| 2026-12-09 | P11 | Team | Physical measurement reported in chat | PASS (team report): the 10 m bar on the printed technical A3 sheet measured 40 mm. [Evidence](../docs/evidence/P11_coldstart.md) | P11 checks complete; site preflight remains open. | Working tree |

| 2026-12-09 | P12 | Codex browser audit after P11 | Codex | Live B route shift 30.00 m², invalid zero width refused, B section +0.33 m and revised overlap 84.00 m² matched selected XYZ and A3. A stayed fixed. [Evidence](../docs/evidence/P12_review.md) | Named review requested; real-site release BLOCKED. | Working tree |

| 2026-12-09 | P12 | Asude K. Çoban selects cases; Codex executes | Participant report and live editor | Height +0.30 m matched the section, PDF and XYZ. Width −2 m rejected. Asude reported the review sufficient. [Audit](../docs/AUDIT.md) · [Evidence](../docs/evidence/P12_review.md) | Classroom review recorded. Real-site release BLOCKED. | Working tree |

| 2026-12-09 | P13 | Codex package and preflight | Codex | A2 board with pair text, selected B XYZ and A3, byte-matched clean handoff, 21 tests, structure and design checks PASS. [Evidence](../docs/evidence/P13_package.md) | Official release BLOCKED on unresolved site assumption in LF clean checkout. Final tag and package review pending. | Working tree |

| 2026-12-09 | P13 | Published site reference review | Codex | Replaced example measurements in README with official dimensions and named approach stair counts. Located the municipal as-built plan reference in Wilson's thesis. [Evidence](../docs/evidence/P13_package.md#published-site-references) | Route-specific field measurements NOT_RUN. Site preflight remains BLOCKED. | Working tree |

| 2026-12-09 | P13 | Team field visit | Participant report | Team reports checking previously supplied values at Anıtkabir with a tape measure and professional instruments. [Evidence](../docs/evidence/P13_package.md#subsequent-field-confirmation) | Team confirmed 1% longitudinal slope and 1% crossfall. Selin Sahin and Asude K. Coban confirmed a 13.93 m minimum clear width measured on site. Five results documented in the [measurement sheet and schematic](../docs/evidence/P13_olcum_foyu.md). Exact point locations pending. | Working tree |

| 2026-12-09 | P13 | Final classroom handoff | Codex | Confirmed north arrow and 0–300 m scale in team map; recorded field and implementation conditions. All 21 Cargo tests and release artifact/evidence hash comparisons passed. [Evidence](../docs/evidence/P13_package.md#final-package-scope) | Classroom package ready. Previously observed real-site BLOCKED result remains recorded. | See Git history |
