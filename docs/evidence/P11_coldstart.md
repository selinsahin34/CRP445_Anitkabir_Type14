# P11 clean-checkout evidence

- Tested `1d6a8a4c982a548b1bf6a1c822840b68250affe3` on Windows 10 build 19045, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`. Codex performed the technical replay in a clean local clone (`git clone --no-hardlinks --local`), a fresh Cargo cache and build target, and a new Chromium profile. No build artifact from the original checkout was used.
- First obstruction and recovery: the old README directed the reviewer to the generic root. On port 7442, verified that the generic mass inspector lives at `/` and the project editor at `/type14`. Updated the README and repeated the browser workflow at the corrected route on port 7443.
- First dependency attempt from an empty isolated Cargo cache failed on `https://index.crates.io/config.json` with connection error `[7]`. Retried with registry access and `cargo fetch --locked` succeeded. The fresh target ran `cargo fmt --check`, `cargo test --locked --offline` (21 tests passed) and `cargo run --locked --offline`. Terminal output: `CRP445 studio starter: http://127.0.0.1:7443/`.
- PASS: opened the checkout-relative [saved K1 project](../exports/project.json) through **Proje JSON aç** in Chromium. A / event-a started at Y = 19 m, area 240.00 m² and overlap 144.00 m². At Y = 27 m, overlap was 0.00 m² and the hatch disappeared. Moving only A's 6 m band start from Y = 21 m to 22 m caused 24.00 m² overlap and restored the hatch. B / event-b retained Y = 27 m, band start Y = 21 m and identical comparison geometry.
- PASS: reopened the baseline file and changed A's threshold from +0.15 m to +0.45 m. The section preserved the entrance labels and showed +0.45 m. Overlap stayed 144.00 m² and the ID stayed event-a. Downloaded project, selected XYZ and A3 via the editor. Reloaded, opened the downloaded project and observed the same overlap and new height. The checkout's sample outputs stayed untouched.
- PASS, digital PDF measurement: opened and rendered the two 420 × 297 mm pages from the cold download. Sheet 2 identified Variant A / event-a and an XYZ Z range of 0.00–0.45 m, matching the selected scene. The 10 m bar measured 40 mm and the deck-width line measured 96 mm (24 m at 1:250).
- NOT_RUN: the other partner's independent cold start, fixture review and physical actual-size A3 measurement. Site preflight remains BLOCKED by the earlier unresolved evidence.

Paths changed: README.md, docs/RECOVERY.md, docs/TEAM.md, this P11 evidence file and the current phase records.

## Visible editor follow-up

- Opened the clean checkout's project through the VS Code editor at port 7443. Observed A / event-a at Y = 27 m with 0.00 m² overlap, then restored Y = 19 m and set height to +0.45 m. Status returned to 144.00 m² and the section showed +0.45 m, 24.00 m width and both entrances.
- A new download from that visible tab was not executed because automatic review hit its usage limit. The earlier cold-run download was rechecked and still contains both A3 pages for A / event-a with Z max +0.45 m. Independent partner and physical print checks remain NOT_RUN.

## Partner follow-up

- The user identified themselves as the other team member and reported repeating P11. This is a participant-reported repeat. No physical ruler measurement or separate command output was provided.
- Physical A3 measurement remains NOT_RUN. The 40 mm measurement already recorded is from the PDF.

## Same-computer review confirmation

- The user confirmed that the other team member completed the P11 workflow on this computer. The user also reported that the instructor approved using the same computer for the two team members' work. The approval reported here concerns the shared computer.
- Codex remotely rechecked the downloaded A / event-a PDF: two A3 pages, Z maximum +0.45 m and a 40 mm digital length for the 10 m scale bar. A physical ruler reading has not been supplied and remains NOT_RUN.

## Physical print check

- The team reported measuring the 10 m scale bar on the printed P11 A3 technical sheet (02/02) at **40 mm**. This matches the expected 1:250 scale and the separately verified digital result. The physical reading is team-reported.
