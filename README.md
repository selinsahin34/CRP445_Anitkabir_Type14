# Type 14 — Square Layout Studio

The team designing a temporary exhibition for Anıtkabir Ceremonial Plaza compares a center and an edge placement of the same deck, preferring the one that occupies less of the walking band between two entrances.

## Open the repository

Start with [context/ANTI_AMNESIA.md](context/ANTI_AMNESIA.md), then [context/PLAN.md](context/PLAN.md) and the current file in [prompts/PROMPTS.md](prompts/PROMPTS.md). [docs/BRIEF.md](docs/BRIEF.md) holds the approved interview. [docs/SPEC.md](docs/SPEC.md) holds the type contract and K1.

## Run and review

The generic course starter runs from the repository root with `cargo run --locked` at http://127.0.0.1:7431/. Windows verification used Rust and Cargo 1.100.1 with the x86_64-pc-windows-msvc toolchain, Visual Studio Build Tools 2022, and Windows SDK 10.0.26100.0. Run `cargo fmt --check` and `cargo test --locked` to check formatting and tests. See [P01 smoke evidence](docs/evidence/P01_smoke.md) for observed results and pending checks. This starter is a generic massing example, not the Anıtkabir model.

At P13 link the generated project, K1 exchange, selected XYZ, A3 atlas and studio board from docs/exports. Read [reference/project_format.md](reference/project_format.md) for export conventions.

The course package stays alongside this repository. Keep the repository-local reference files available in a clean checkout.
