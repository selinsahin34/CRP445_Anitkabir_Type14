# P13 classroom package and preflight

Reviewed implementation commit: `74e0e53fb1fe63841d488e5b801b1c9e723b4b74` (P12 sign-off; unchanged P10 application code). P11's cold run and physical 40 mm report were recorded in `5268e1d`.

## Package and selected design

- Retained both 24 × 10 m deck placements, the 72 × 48 m K1 site, the fixed 6 m band, +0.15 m maximum deck elevation and the common camera. Selected B / event-b in the editable project. Rust served the selected project, XYZ and two-page A3 atlas. A overlaps 144.00 m², B 0.00 m². Both are 240.00 m². The separate K1 exchange remains 144 m².
- Created and visually reviewed the independent vector [A2 board](../exports/board.pdf), 594 × 420 mm, using the supplied team text, matched A/B drawings and B's plan. It names B and labels the classroom basis and remaining site uncertainty.
- Opened and inspected both [A3 sheets](../exports/drawing.pdf). Page 2 identifies B / event-b, zero overlap, Z range 0.00–0.15 m and the 24 m deck. The cut is at Y = 24 m and the platform starts at Y = 27 m, so the selected deck is outside that cut. Digitally measured the selected deck width at 96 mm, and the 10 m bar at 40 mm (1:250). The previous physical print measurement was reported for the P11 A atlas. A new physical print of the selected B atlas was not measured.

## Checks

- PASS: the course `verify_submission.py .` initially refused the missing board and two undersized screenshots. After creating the board and recapturing slots 04 and 05, both the working copy and LF clean checkout returned **STRUCTURE: PASS**. The six screenshots meet the checker. Slot 06 shows the selected B atlas.
- PASS: used a clean Chromium profile and opened the packaged JSON at 1440 × 900. B / event-b reopened with 240.00 m² and 0.00 m². Tested 390 × 844 without horizontal overflow. Switching to A and moving Y = 19 m to Y = 27 m changed overlap 144.00 → 0.00 m² and removed the hatch. Captured the 390 px viewport at 2× device density. B's recorded placement stayed fixed.
- PASS: course `quality/verify_design.py`'s callable `check_design(root, "14")` checked the selected scene and vector A3 and returned a measured 40.0 mm bar. The board contains selectable text and no raster images.
- PASS: used a clean LF checkout of the reviewed commit with only the P13 artifacts overlaid. Ran `cargo fmt --check`, `cargo test --locked --offline` (21 tests) and `cargo run --locked --offline`. On port 7444, reopened the saved B project, matched the B scene and regenerated identical A3 PDF bytes.
- BLOCKED: in the normal Windows checkout the site source check encountered changed CRLF bytes in `plaza_source_record.md`. The source matched its recorded SHA-256 with LF bytes. With `git clone -c core.autocrlf=false --no-hardlinks --local` the original bytes were preserved, and both `verify_quality.py . --stage site --allow-teaching-site` and `verify_quality.py . --stage release --allow-teaching-site --expect-commit 74e0e53fb1fe63841d488e5b801b1c9e723b4b74` returned **BLOCKED. Unresolved release-critical assumption. Verify it or narrow the claimed result.** No site sources or hashes were edited.
- The published plaza dimensions support identifying the real site. Registered geometry, verified access and permissions, approach locations and measured width, headroom, rim step, slope and crossfall remain unresolved. The team review and jury on the final P13 package have not been reported. No release tag was created.

## Published site references

- The [Anıtkabir Command](https://www.anitkabir.tsk.tr/20_ingilizce/02_insaasi/anit_blok_hakkinda.html) reports a 129 × 84.25 m plaza, three steps on each side and a 262.20 × 12.80 m Lions Road with 26 steps at its start. The [Ministry of Culture and Tourism](https://www.ktb.gov.tr/EN-103960/ankara---anitkabir-ataturks-mausoleum.html) reports 28 steps at the Çankaya flagpole approach.
- [Wilson, Figure 1.25](https://open.metu.edu.tr/bitstream/handle/11511/17194/index.pdf#page=46) credits the Ankara Municipality Department of Public Works for the as-built site plan. The [French Arkitekt study](https://www.persee.fr/doc/cemot_0764-9878_1994_num_18_1_1117?pageId=T1_326) traces the design and construction history. The [METU structural study](https://jfa.arch.metu.edu.tr/uploads/docs/sayilar/sayi-27-1/125-138.pdf#page=2) covers the stairs to the mausoleum. These sources did not establish the five route-specific measurements required by Type 14. README now records the published facts. Site preflight remains BLOCKED.

Files changed: README.md, P13 plan and prompt log, the selected project/XYZ/A3, A2 board, slots 04–06, this evidence file and the draft hash-bound `release.json`.

The team reported a single 13.93 m cross measurement and two Google Earth Pro elevation profiles for the Lions Road–plaza connection. They proposed a 15 cm riser assumption and reported an open-air appearance from an aerial photo. The images were unavailable for inspection. [README](../../README.md#aslanlı-yoltören-meydanı-bağlantısı-için-ekip-notları) records the reported values. The field checks remain NOT_RUN.

### Subsequent field confirmation

The satellite map shared by the team in chat visibly includes a north arrow at lower left and a 0–300 m graphic scale at upper left. The Lions Road–Ceremonial Plaza connection is visible. This confirms the map annotations. Registration of the Rust model to the map has not been checked. The team supplied three implementation conditions covering public circulation, accessible platform use and protection of historic paving. They are recorded in README as design conditions. Site-specific permission for an actual installation was not established.

### Final package scope

The existing [site dossier](../site/site.json) provides a preliminary transformation from EPSG:3857 to EPSG:32636 and local metres. Scaling the selected long side to 129.00 m gives an adjacent side of 83.36 m, about 0.89 m below the published 84.25 m. This passes the dossier’s 2 m classroom screening tolerance. The exported 72 × 48 m K1 rectangle and circulation band retain the course fixture dimensions. Their overlap result applies to K1. Real-site release still requires registered site geometry and resolution of site-specific access and installation rules.

The [measurement sheet and schematic](P13_olcum_foyu.md) consolidate the five checks from the team's reported notes. Exact measurement point coordinates were not supplied.

The team reports visiting Anıtkabir and checking its previously supplied values on site with a tape measure and professional measuring instruments. The team confirmed the 13.93 m cross measurement, the 15 cm riser and the open-air condition. The original elevation ranges remain documented as Google Earth Pro profiles. The team subsequently confirmed a 1% longitudinal slope and a 1% crossfall measured on site at the crossing. The team supplied reported values without a georeferenced point sketch. Selin Sahin and Asude K. Coban subsequently confirmed that they measured 13.93 m on site at the narrowest clear point of the crossing. The field visit is recorded as a participant report. The official site gate remains BLOCKED.
