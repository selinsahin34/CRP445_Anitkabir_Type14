# Type 14 — Square Layout Studio

## Studio decision

Place activity, sitting and planting patches around a continuous route through a public square.

## K1 and independently authored cases

- Given: Use a 72 m × 48 m base. A horizontal walkway occupies y = 21–27 m. Set an event patch 24 m × 10 m with its lower y coordinate at 19 m.
- Expected: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.
- Exchange: square.event_overlap_m2 in m2; see reference/exchange_samples/type_14.json.
- Boundary: Edge contact alone is not positive-area conflict. Invalid widths and out-of-site patches require an actionable message.
- Independent physical proof: Change an event deck height from +0.15 to +0.45 m and locate its changed access threshold in section while retaining the horizontal route conflict. The second door and unchanged ground datum stay visible.

## Rust model and interaction

For axis-aligned core geometry, intersect common X and Y intervals. A positive area is a conflict. Contact along a boundary alone is zero-area overlap.

Build a stepped or flat public-ground model with movable event decks, walking bands and trees. Intersect deck footprint and walking band on the same datum.

Interaction: Move a measured event patch and adjust the cross-square route; show the polygon of encroachment. Refusal: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry.

## Site, comparison and deliverable

Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses. Keep entry pair and overall square equal. Compare central versus edge programming and document the pedestrian trade-off.

Technical view: Two square axonometrics and one measured circulation plan or section with event deck and preserved path. Match the A/B site and camera. Export the accepted two-sheet A3 from the selected Rust model and apply the shared release contract.

## Pair brief

Read [BRIEF.md](BRIEF.md) for the approved project-specific decisions.
