# Prompt index and actual run log

| Phase | In-repository prompt | Result |
| --- | --- | --- |
| P00 | [P00_scaffold.md](P00_scaffold.md) | Scaffold created from the approved interview |
| P01 | [prompts/P01_context.md](P01_context.md) | NOT_RUN |
| P02 | [prompts/P02_plan.md](P02_plan.md) | In progress; site preflight BLOCKED |
| P03 | [prompts/P03_tests.md](P03_tests.md) | NOT_RUN |
| P04 | [prompts/P04_geometry.md](P04_geometry.md) | NOT_RUN |
| P05 | [prompts/P05_editor.md](P05_editor.md) | NOT_RUN |
| P06 | [prompts/P06_drawing.md](P06_drawing.md) | NOT_RUN |
| P07 | [prompts/P07_instruments.md](P07_instruments.md) | NOT_RUN |
| P08 | [prompts/P08_exchange.md](P08_exchange.md) | NOT_RUN |
| P09 | [prompts/P09_signature.md](P09_signature.md) | NOT_RUN |
| P10 | [prompts/P10_harden.md](P10_harden.md) | NOT_RUN |
| P11 | [prompts/P11_coldstart.md](P11_coldstart.md) | NOT_RUN |
| P12 | [prompts/P12_audit.md](P12_audit.md) | NOT_RUN |
| P13 | [prompts/P13_package.md](P13_package.md) | NOT_RUN |

| Date | Phase | Driver and navigator | Tool/model | Command, result and evidence | Kept, rejected or deferred | Commit |
| --- | --- | --- | --- | --- | --- | --- |
| Setup run | P00 | Selin Şahin and Asude Kçoban; Selin drives first. Asude contribution: pending input from Asude. | ChatGPT and Codex in VS Code. | docs/BRIEF.md and P00_scaffold.md | Source code and gates deferred to their phases | Authorship 0b79537d1ebbba26b19aeea4de36c9c3addaec65 |
| 2026-12-09 | P01 | Selin drives; Asude contribution pending | ChatGPT and Codex in VS Code | `cargo fmt --check` PASS; `cargo test --locked` PASS (11 tests); `cargo run --locked` starts on localhost. A/B inspector edits and generic boundary checks observed. First render: docs/evidence/P01_first_render.png. Details: docs/evidence/P01_smoke.md. | Generic starter retained; project-specific K1 live probe and partner review pending | See Git history |

| 2026-12-09 | P02 | Selin and Asude; calculation assistance recorded | ChatGPT and Codex in VS Code | Site dossier and QGIS preliminary check recorded; preflight BLOCKED on missing grid north. See docs/evidence/P02_site.md. | Registration, site access and verified independent controls pending | See Git history |

Before a phase, adapt its draft against docs/BRIEF.md and commit the pair's changes. Append real run results. The example outputs in the course pack are reading aids.
