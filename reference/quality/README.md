# Production quality protocol

The course pack stays beside the submission. Open 03_BUILD_AND_SUBMIT/checks and run its Python tools with the path to your private project. The shared Rust starter is a working reference, and each numbered project must earn its own release.

## 1. Lock the site before designing

Copy site.template.json as docs/site/site.json and fill it with team-owned evidence. Save the permitted, minimised field survey, drawing control data or source extract under docs/site. Record file SHA-256, origin, permission, date, canonical metre origin, axes and grid north. Record two independently measured segments: a calibration anchor and a different control segment. Explain tolerances before looking at the desired result.

A release-critical claim needs a verified source. Use unknown for unresolved facts and narrow the claimed result. Where fieldwork is unavailable, obtain approval for a teaching site, label the mode teaching and use the explicit teaching-site flag. The setting never converts reference values into observations from a real place.

    python verify_quality.py /path/to/project --stage site

## 2. Build the change, then test the claim

Open the acceptance contract and K1 in the Type Library, or read them in reference/ inside the project after setup. Name a real editor action, Rust function and fixture. Run K1, the exact boundary, a perturbation across it, bad input and A/B isolation. An unchanged screenshot, static K1 display or interface-only calculation does not prove a Rust edit. Include at least one change in your actual studio scheme that came from running the check.

Run fmt, Clippy, test and release build from the lockfile. Review desktop and narrow viewports, keyboard edit/recovery, project reopen and a selected XYZ export plus app-generated two-sheet A3 PDF. Install PyMuPDF for release preflight with python -m pip install pymupdf. Use one real K1 fixture separate from your surveyed site. See the advanced prompt examples for concrete instructions about state, provenance, test boundaries, untrusted imports and observable evidence.

## 3. Bind the evidence to the actual release

After reviewing the implementation, note its full commit SHA. An evidence-only commit may follow. Archive the exact checks as local text or screenshots in docs/evidence. Create the receipt with this helper. It prints JSON to stdout and refuses missing artifacts. Save the output as docs/evidence/release.json; it contains NOT_RUN for all checks.

    python quality/prepare_receipt.py /path/to/project --commit FULL_IMPLEMENTATION_SHA

Record the true status, observed result, evidence file and SHA-256 for every gate. The site review, design review and clean start also need a named human. Do not replace an old verified file and copy a new hash without repeating the affected check. Use a new receipt if the board, project, XYZ scene, A3 PDF, exchange or source dossier changes.

    python verify_quality.py /path/to/project --stage release

A reviewer can add --expect-commit FULL_IMPLEMENTATION_SHA to compare against the reviewed SHA. A structural PASS accounts for files, status and recorded artifact identity. A reviewer still opens the board, tests the app, compares the implementation commit with the submission history, and checks real-world claims. Unsupported or not-run checks block release. Teaching approval is an explicit, labelled exception for site evidence.

In the site template, record coordinates.vertical_datum. State the measured or declared meaning of +0.00 m and the direction of Z. Record the evidence source or teaching assumption alongside the measured XY registration.

## Rules and rates on a site in Türkiye

Copy the v3 site template to docs/site/site.json. Keep source coordinates and the reproducible transform to local metres, source horizontal reference, vertical datum and grid north. For Types 02, 04 and 07 also record geographic north.

Use TURKIYE_SOURCES.md as a starting point. Give each rule a stable ID, matching site ID, jurisdiction, applicability scope and a named parameter. A verified applicable rule needs a title, source link, clause, edition or effective date, review date, value, unit and a hashed supporting file. Use the same ID in the inspector or atlas. For a sourced site input, the clause field can be a survey sheet or a dataset reference. For non-applicability explain the reason and retain the supporting evidence.

Choose classroom_assumption, sourced_site_input, verified_applicable_rule, unresolved or not_applicable. An approved teaching setup can run classroom inputs. A measured-site claim needs site evidence. If an authority condition or a full standard cannot be obtained, mark the value unresolved and narrow the claim.

For Type 25 add rate_basis entries named sale, core and allowance. The optional Type 21 extension adds a pipe entry. Supply role, currency TRY, unit (TRY/m2_sellable, TRY/m2_gross, TRY or TRY/m), integer amount_kurus, source_id, as_of as an ISO date, geography, denominator, basis, vat and allowances. Set kind to official_benchmark, market_indication, project_quote or classroom_assumption. An official benchmark has a published purpose. Market evidence needs geographic and temporal coverage. A quotation needs scope and inclusions.

The release verifier checks file and numerical properties without running submitted code. A named reviewer checks applicability and physical design implications. Record the unexpected live edit, the digital scale measurement and an independently checked dimension. Record a physical print separately if one was made.
