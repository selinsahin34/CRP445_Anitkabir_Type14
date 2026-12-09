# Type 14 — Square Layout Studio

The team designing a temporary exhibition for Anıtkabir Ceremonial Plaza compares a center and an edge placement of the same deck, preferring the one that occupies less of the walking band between two entrances.

## Open the repository

Start with [context/ANTI_AMNESIA.md](context/ANTI_AMNESIA.md), then [context/PLAN.md](context/PLAN.md) and the current file in [prompts/PROMPTS.md](prompts/PROMPTS.md). [docs/BRIEF.md](docs/BRIEF.md) holds the approved interview. [docs/SPEC.md](docs/SPEC.md) holds the type contract and K1.

## Run and review

Start in the root of a clean checkout, where `Cargo.toml` is located. Windows verification used Rust and Cargo 1.100.1 with the x86_64-pc-windows-msvc toolchain, Visual Studio Build Tools 2022, and Windows SDK 10.0.26100.0.

```powershell
cargo fmt --check
cargo test --locked
cargo run --locked
```

Keep the terminal open and use the [Type 14 editor](http://127.0.0.1:7431/type14). If port 7431 is occupied, run `$env:CRP445_PORT = '7442'` before `cargo run --locked`, then open [the editor on port 7442](http://127.0.0.1:7442/type14). The server's root page contains the generic course starter.

In **Taşı**, select **Proje JSON aç** and choose [docs/exports/project.json](docs/exports/project.json) from your checkout. Choose **Alternatif A**. The inspector shows `event-a` with **Y = 19 m** and **144.00 m²** overlap. Change **Y (m)** to `27` and select **Uygula**. Expect **0.00 m²** overlap and no hatch. Use **A3 çizim indir** while the required alternative is selected. The teaching square is 72 × 48 m. See the [recovery and cold-review record](docs/RECOVERY.md) for the route and height checks.

At P13 link the generated project, K1 exchange, selected XYZ, A3 atlas and studio board from docs/exports. Read [reference/project_format.md](reference/project_format.md) for export conventions.

The course package stays alongside this repository. Keep the repository-local reference files available in a clean checkout.
