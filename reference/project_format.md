# Project files and drawings

Use your own versioned project schema. The submitted design JSON carries at least these top-level keys.

| Key | Meaning |
|---|---|
| schema | Non-empty application-specific version string such as crp445.studio.15/1 |
| units | m, for the normalised drawing coordinates |
| site | Object describing the shared site and its scales or supporting data |
| variants | Array of at least two independent variant objects with distinct string id values |

Here is a shape, not a complete design file.

```json
{
  "schema": "crp445.studio.15/1",
  "units": "m",
  "site": {"source": "Course fallback, reference geometry", "width_m": 16},
  "variants": [
    {"id": "A", "label": "Continuous shade", "geometry": []},
    {"id": "B", "label": "School forecourt", "geometry": []}
  ]
}
```

Replace empty geometry with the real editable model. The toy starter's project schema is deliberately simpler. Extend or migrate it explicitly when implementing your type. Validate before applying imported data. Any out-of-site design state that you intentionally allow as an editable draft needs a visible status.

Export the selected accepted XYZ scene and drawing.pdf, a two-sheet landscape A3 vector atlas. Use a matched A/B orthographic comparison and a measured technical sheet for the selected variant. Supplementary SVG is optional. The distinct board.pdf records the studio argument.

A required K1 teaching exchange uses **crp445.studio-exchange/2**. Copy the envelope shape from your numbered exchange sample, then produce it from your Rust model. Its producer_type is the two-digit type number, scenario is K1, and quantities contains one object with key, unit, numeric value and non-empty source. Keep the printed key and unit exactly. The K1 source is a teaching case. Type 25 adds the dated currency basis in its supplied exchange template.

Inter-team import is optional. For import, match measurement meaning, site and scenario as well as units. Reject unsupported schemas and retain the open project. Keep private information out of public evidence.


## Editor preview and implementation conventions

In the student handout, open 01_CHOOSE_TYPE/demo_gallery.html locally and choose a type. The browser previews switch A/B, orbit, switch to plan, toggle local axes and zoom. The printed K1 indicator is a fixture value; the previews do not execute the type-specific Rust check. The assignment's Rust starter is a separate implemented reference.

A strong student editor has three coordinated regions: a selectable site/alternatives area; one scale-aware canvas; and an inspector with explicitly named inputs, units and check states. If text or graphics disappear from a small screen, provide an equivalent focused view and a keyboard path to the main edit.

For geometry, specify a stable local origin, axis direction, measurement units and named tolerance. Keep the screen transform out of the model. Preserve stable object IDs across selection, warning, undo and export. Evaluate and draw the same variant. Invalid forms should preserve valid model state; a committed draft should retain its warning.

Each type card lists candidate Rust records, a type-specific measure invariant, a visible error or draft state and a live review probe. Choose concrete types and names that fit your model and document the decision in SPEC. A reviewer must be able to identify which selected model record produced the drawing and check.


## Proof carried with the design

Before an accepted export, identify which selected alternative generated the XYZ mesh, measured technical sheet and check. Save project, exchange, board, XYZ scene and A3 atlas before hashing them into the release receipt. A changed file requires the affected check to run again. Site metadata and its evidentiary files are governed by quality/site.template.json and the site verifier; a local-metre model does not certify real dimensions or permission on its own.


## Accepted 3D scene exchange

Write docs/exports/model_3d.json as an inspectable derivative containing exactly the selected variant's geometry.

    {
      "schema": "crp445.scene/1",
      "units": "m",
      "variant_id": "A",
      "objects": [
        {
          "id": "access-ramp-01",
          "vertices": [[0,0,0],[6,0,0.3],[6,1.5,0.3],[0,1.5,0]],
          "faces": [[0,1,2,3]]
        }
      ]
    }

Each vertex is a finite local XYZ triple. Faces contain three or more indices into the same object's vertex list, numbered from zero. Use consistent polygon winding or triangulate. Include all relevant visible proposed geometry, a meaningful Z-dependent surface or solid, consistent IDs and a vertical datum in the site record. Meshes with flat context objects are fine. The verifier needs at least one non-flat referenced object. Avoid degenerate faces and duplicate IDs. The model is a geometry exchange. Save editable parameters and both alternatives in project.json so the model can be regenerated.

## PDF preflight contract

Generate docs/exports/drawing.pdf from the accepted Rust state. Use two A3 landscape sheets with embedded typefaces and selectable captions. Keep drawing geometry and dimension lines as vector paths. A georeferenced image can appear as a subordinate basemap.

1. Use the same camera, world extent and rendering scale for two orthographic views. Caption each as Variant followed by the exact saved ID, for example Variant A.
2. Identify the selected model variant with the same caption convention. Include the plan and card-specific section, profile or elevation. Label Scale 1:N, Units: m and the scale bar (for example, 10 m scale bar). The printed length of that example bar is 40 mm at 1:250.
3. At actual size, measure the bar and one independent dimension. A height, shadow, slope or clearance mark should match the companion technical view. Repeat after a reviewer-chosen geometry edit.
4. Add selectable **XYZ Z range: <min> to <max> m** on sheet 2, computed from referenced vertices. Position each horizontal bar directly above its label with an adjacent ratio. The Rust reference reserves RGB (0.125, 0.313, 0.266) and the CRP445ScaleBar marked-content tag for the main stroke.
5. Show one applied source or assumption and its evidence state on the drawing or inspector. Include a selectable lira value on a Type 25 atlas. Human review checks correspondence beyond the XYZ range, site applicability, legibility and the independent dimension. Record digital measurement separately from any actual-size printing. A changed file invalidates its saved hash.

## Type 25 currency and localized entry

Use **feas.residual_try**, unit **TRY** and a JSON number in major lira for K1. Keep the explicit currency basis in the supplied Type 25 exchange template. Internally use integer kuruş or explicit decimal arithmetic. Multiply rates against named area bases and round each extended monetary line once to the nearest kuruş, with ties away from zero, before summing. Solve break-even from the unrounded quotient and round the quoted rate for display. For K1, 53 million TL divided by 2,400 m² gives 22,083.333… TL/m². Reusing the rounded 22,083.33 TL/m² as an input leaves an 8 TL shortfall.

Use TL in prose and ₺ immediately before the digits in displays, following TCMB guidance. A display example is **₺19.000.000,00**. Accept plain whole amounts, **30000,00** or correctly grouped **30.000,00**. A grouped amount needs a decimal comma. Refuse ambiguous **1.234**, exponent notation, misplaced groups and more than two fractional digits. A negative amount displays as **-₺1.234,50**. Check price and cost domains separately. JSON uses an ungrouped decimal dot. The starter massing geometry fields accept canonical dot-decimal numbers and its monetary example accepts Turkish input.

Identify historical fictional-currency records by their v1 envelope and original unit/key. Preserve that basis if you display them. Block those amounts from TRY calculations and current K1. To use a new TRY scenario, replace the input with dated evidence and record its geography, denominator, VAT and allowances. Keep the historical record intact.

The 100 m² sensitivity changes sellable area alone at fixed gross area, rates and allowance. For break-even, hold gross area, sellable area, core cost and allowance fixed and solve for the sale rate. Record an original measured-site design decision separately. Optional Type 21 route costs use TL/m, encoded TRY/m.
