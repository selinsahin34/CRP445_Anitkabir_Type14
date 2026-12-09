# P12 technical pre-audit

- Tested `1d6a8a4c982a548b1bf6a1c822840b68250affe3` from P11's clean checkout server on port 7443. Evidence below is a Codex technical replay. The independent human reviewer and their chosen cases remain NOT_RUN.
- PASS: posted the committed [K1 project](../exports/project.json) to `/api/type14/study`. A / event-a gave 24 × 10 = 240 m² and 24 × 6 = 144 m². With B fixed, Y = 26.875 m gave 3.00 m² overlap and a 0.125 m intersection depth. Y = 27 m gave 0 m² and no intersection rectangle. B's full drawing response stayed identical.
- PASS: with A's original Y = 19 m, changed width to 18.50 m and height to +0.38 m. Measured area 185.00 m² and overlap 111.00 m². Submitted this study to `/api/type14/portable/scene` and `/api/type14/portable/drawing`, first with A selected and again with B selected. PyMuPDF measured the digital 10 m bar at 40 mm in both atlases. The selected labels and XYZ matched A / event-a at 74 mm deck width and +0.38 m, then B / event-b at 96 mm deck width and +0.15 m. Both were two-page PDFs.
- PASS: −0.125 m deck width returned HTTP 422 with a prior-state-preserved message. A project with both object IDs set to event-a was refused with HTTP 422. At X = 48.002 m, A was a visible-boundary draft in the model response and the drawing exporter returned HTTP 422. Repeated the valid edited study and recovered the 111.00 m² result.
- The first API and PDF assertion scripts used accented literals passed through the Windows console and misread those assertions. Reran with encoding-independent matching and observed the results above. The application and saved production examples were not changed.
- PASS: checked the six screenshot paths in `reference/contract.json`. All six files are present. Studio board and release receipt are pending; this audit did not generate either.
- Provenance: verified the official plaza description and the published regulation's scope. [Independent audit record](../AUDIT.md)
- Release status: real-site preflight BLOCKED, human audit NOT_RUN. P11's human and physical print controls remain open. Updated only the audit, this evidence and P12 phase records.

## Follow-up after the P11 commit

- PASS on the same P10 model, unchanged by P11 commit `5268e1d`: opened the Type 14 editor on port 7443 in a new Chromium profile. Selected B / event-b at Y = 27 m and moved the band start from Y = 21 m to Y = 22.25 m, leaving width at 6 m. The result was 30.00 m² (24 m × 1.25 m). A's comparison drawing stayed identical. The API also reported different bands, disabling a controlled placement recommendation.
- PASS: attempted a 0 m strip width, saw browser range validation and retained 30.00 m². Cancel restored the 6 m field. A separate API attempt with depth 0 returned HTTP 422. Restoring the band to Y = 21 m gave 0.00 m².
- PASS: with the band restored, changed B to Y = 23.50 m and height to +0.33 m. The browser showed 84.00 m², the section labelled event-b at +0.33 m, and A held its previous drawing. The Rust XYZ and [selected B technical sheet](../screenshots/P12_selected_b.png) matched 84.00 m² and Z maximum +0.33 m. The digital A3 width line was 96 mm and the 10 m bar was 40 mm.
- These cases were chosen and executed by Codex. The named peer's independently chosen perturbation, negative input and design critique have been requested and remain NOT_RUN. P11's partner repeat and physical 40 mm reading were subsequently reported and committed.

## Reviewer identified

The user identified **Asude K. Çoban** as the P12 reviewer. Her chosen change, negative input and observations have not yet been provided. The earlier technical results are recorded separately.

## Asude K. Çoban's selected inputs

- Asude selected a height of +0.30 m and an invalid width of −2 m. Codex applied the inputs in the visible Type 14 editor. A / event-a started at Y = 19 m, width 24 m, height +0.45 m and 144.00 m² overlap. Applying height +0.30 m preserved 240.00 m² deck area and 144.00 m² overlap. The section displayed +0.30 m and 24.00 m, both entrances remained visible, and B / event-b still showed 0.00 m².
- Applying −2 m width triggered a minimum-value warning. The existing drawing and 144.00 m² overlap remained visible. Cancel restored the 24 m field. The same value in a portable project returned HTTP 422.
- The Rust scene and [reviewer-selected A technical sheet](../screenshots/P12_reviewer_a.png) showed A / event-a at Z = +0.30 m. The PDF scale bar measured 40 mm and its 24 m line measured 96 mm, digitally. Asude selected the inputs; Codex executed and verified the technical test. Her own observation and assessment of the design claim have not yet been reported.

## Reviewer conclusion

After the two reviewer-selected cases were shown and their results reported, Asude K. Çoban indicated that the review was sufficient. The recorded scope is the K1 teaching comparison and the tested edit/rejection workflow. The reviewer did not report a field clearance measurement or a new real-site approval. P12 reviewer sign-off for this review is recorded as participant-reported. Real-site release remains BLOCKED.
