# Cold start and recovery

## Start from a clean checkout

Run the commands in [README](../README.md) from the checkout root and use the server address with `/type14` appended. Keep the terminal open. The [saved teaching project](exports/project.json) is checked in with both variants.

| Symptom | Recovery |
| --- | --- |
| Page shows a generic mass inspector | Append `/type14` to the address printed by the terminal. |
| Address already in use | Set `$env:CRP445_PORT = '7442'` in PowerShell and rerun `cargo run --locked`. Use `/type14` on the new port. |
| First dependency fetch fails | Record the first Cargo error. Check access to the registry named in the error and retry `cargo fetch --locked`, then rerun the failed command. A machine with the required packages already cached can run `cargo test --locked --offline`. |
| Editing fails after the local server stops | Restart `cargo run --locked` with the same port. Retry **Uygula** once the page reconnects. For a new browser session, reopen the saved JSON from **Taşı**. |
| Project file is refused | Keep the open project, check that the file uses schema `crp445.studio.14/1` and units `m`, then reopen the valid file. |
| A3 download is disabled | Inspect both alternatives and move out-of-site platforms or walking bands inside the teaching frame. |

## Repeat the Type 14 edit and export

1. Open [project.json](exports/project.json). Confirm **A · event-a**, Y = 19 m, area 240.00 m² and overlap 144.00 m². Confirm B / event-b is held at Y = 27 m.
2. In A change **Y (m)** to `27` and select **Uygula**. Confirm zero overlap and no hatch. Change **Yaya şeridi başlangıcı Y (m)** to `22`, retaining the 6 m width, and apply. A 1 m intersection across the 24 m deck width gives 24.00 m² and a narrow hatch. Switch to B and confirm its yaya şeridi still starts at 21 m.
3. Reopen the saved project. With A still at Y = 19 m, change **Yükseklik (m)** to `0.45`. Check that the section shows +0.45 m above the datum, both entrances remain visible, overlap stays 144.00 m² and the selected ID stays event-a.
4. Select **A3 çizim indir**. On sheet 2 confirm **Variant A / event-a** and the Z range **0.00 to 0.45 m**. At actual size on A3, the 10 m scale bar should measure 40 mm and the 24 m deck-width line 96 mm. Record physical measurement separately from a PDF measurement.

## Technical cold run

Codex repeated the workflow on Windows 10, build 19045, with Rust and Cargo 1.100.1, from a clean local clone of `1d6a8a4c982a548b1bf6a1c822840b68250affe3`. This was a separate clone with a fresh build directory, freshly fetched Cargo dependencies and a new Chromium profile.

| First observation | Correction and rerun |
| --- | --- |
| The old README opened the localhost root, which showed the generic mass inspector. | Opened `/type14` at the address printed by Cargo and verified the Type 14 editor. Updated the README. |
| In the restricted test environment, the empty Cargo cache could not download crates.io `config.json`. Cargo reported connection error `[7]`. | Retried `cargo fetch --locked` with registry access. The fetch passed. Then `cargo fmt --check`, `cargo test --locked --offline` (21 tests), and `cargo run --locked --offline` passed with that isolated cache. The server printed `CRP445 studio starter: http://127.0.0.1:7443/`. |

The [P11 evidence](evidence/P11_coldstart.md) records the file reopen, route shift, height change and digital A3 measurement. The other team member reported completing the P11 workflow on the same computer with instructor approval for sharing it. The team reported measuring the 10 m bar at 40 mm on the physical A3 print. This agrees with the digital measurement.
