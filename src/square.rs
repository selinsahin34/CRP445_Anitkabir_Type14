//! Type 14 axis-aligned teaching geometry in local metres.

use serde::{Deserialize, Serialize};

const TOLERANCE_M: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Point3 {
    pub x_m: f64,
    pub y_m: f64,
    pub z_m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeckMesh {
    pub vertices: [Point3; 8],
    pub faces: [[usize; 4]; 6],
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Deck {
    pub x_m: f64,
    pub y_m: f64,
    pub width_m: f64,
    pub depth_m: f64,
    pub height_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Band {
    pub x_m: f64,
    pub y_m: f64,
    pub width_m: f64,
    pub depth_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Measurement {
    pub footprint_m2: f64,
    pub overlap_m2: f64,
    pub threshold_m: f64,
    pub ground_m: f64,
    pub conflict: bool,
    pub intersection: Option<Band>,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct Site {
    pub width_m: f64,
    pub depth_m: f64,
}

pub const TEACHING_SITE: Site = Site {
    width_m: 72.0,
    depth_m: 48.0,
};
pub const K1_BAND: Band = Band {
    x_m: 0.0,
    y_m: 21.0,
    width_m: TEACHING_SITE.width_m,
    depth_m: 6.0,
};
pub const TREES: [[f64; 2]; 2] = [[8.0, 7.0], [60.0, 39.0]];
pub const SEATS: [Band; 2] = [
    Band {
        x_m: 10.0,
        y_m: 15.0,
        width_m: 4.0,
        depth_m: 1.0,
    },
    Band {
        x_m: 55.0,
        y_m: 33.0,
        width_m: 4.0,
        depth_m: 1.0,
    },
];

#[derive(Clone, Debug, PartialEq)]
pub struct DeckState {
    pub id: String,
    pub deck: Deck,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SiteReview {
    pub measurement: Measurement,
    pub outside_site: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    pub deck: Deck,
    pub band: Band,
}

#[derive(Serialize)]
pub struct PlacementComparison {
    pub same_deck_size: bool,
    pub same_band: bool,
    pub can_freeze: bool,
    pub lower_overlap: Option<usize>,
}

/// Compare a translation only when the deck dimensions and route match.
pub fn compare_placements(
    placements: [Placement; 2],
    reviews: [SiteReview; 2],
    site: Site,
) -> PlacementComparison {
    let [a, b] = placements;
    let same_deck_size = a.deck.width_m == b.deck.width_m
        && a.deck.depth_m == b.deck.depth_m
        && a.deck.height_m == b.deck.height_m;
    let same_band = a.band == b.band;
    let can_freeze = placements.iter().zip(reviews).all(|(placement, review)| {
        let band = placement.band;
        !review.outside_site
            && band.x_m >= 0.0
            && band.y_m >= 0.0
            && band.x_m + band.width_m <= site.width_m
            && band.y_m + band.depth_m <= site.depth_m
    });
    let [a_review, b_review] = reviews;
    let difference = a_review.measurement.overlap_m2 - b_review.measurement.overlap_m2;
    let lower_overlap =
        (can_freeze && same_deck_size && same_band && difference.abs() > TOLERANCE_M)
            .then_some(usize::from(difference > 0.0));
    PlacementComparison {
        same_deck_size,
        same_band,
        can_freeze,
        lower_overlap,
    }
}

#[derive(Serialize)]
pub struct DrawingSection {
    pub y_m: f64,
    pub deck: Option<[Point3; 4]>,
}

/// Cut along the route centreline, looking in the positive Y direction.
pub fn drawing_section(mesh: &DeckMesh, band: Band) -> DrawingSection {
    let y_m = band.y_m + band.depth_m / 2.0;
    let vertices = &mesh.vertices;
    let deck = (vertices[0].y_m..=vertices[2].y_m)
        .contains(&y_m)
        .then(|| [0, 1, 5, 4].map(|i| Point3 { y_m, ..vertices[i] }));
    DrawingSection { y_m, deck }
}

/// A valid out-of-bounds deck remains visible as a draft; invalid edits do not mutate it.
pub fn apply_on_site(
    active: &mut DeckState,
    candidate: Deck,
    band: Band,
    site: Site,
) -> Result<SiteReview, EditError> {
    if active.id.trim().is_empty()
        || !site.width_m.is_finite()
        || !site.depth_m.is_finite()
        || site.width_m <= TOLERANCE_M
        || site.depth_m <= TOLERANCE_M
    {
        return Err(EditError::InvalidInput);
    }
    let mut validated = active.deck;
    let measurement = apply_deck(&mut validated, candidate, band)?;
    let outside_site = candidate.x_m < -TOLERANCE_M
        || candidate.y_m < -TOLERANCE_M
        || candidate.x_m + candidate.width_m > site.width_m + TOLERANCE_M
        || candidate.y_m + candidate.depth_m > site.depth_m + TOLERANCE_M;
    active.deck = validated;
    Ok(SiteReview {
        measurement,
        outside_site,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditError {
    NotImplemented,
    InvalidInput,
}

/// Apply a valid edit atomically. This teaching model uses the local ground Z = 0 m.
pub fn apply_deck(
    active: &mut Deck,
    candidate: Deck,
    band: Band,
) -> Result<Measurement, EditError> {
    let mesh = deck_mesh(candidate)?;
    if ![band.x_m, band.y_m, band.width_m, band.depth_m]
        .iter()
        .all(|v| v.is_finite())
        || band.width_m <= TOLERANCE_M
        || band.depth_m <= TOLERANCE_M
        || !(band.x_m + band.width_m).is_finite()
        || !(band.y_m + band.depth_m).is_finite()
    {
        return Err(EditError::InvalidInput);
    }
    let p = &mesh.vertices;
    let overlap_x = (p[1].x_m.min(band.x_m + band.width_m) - p[0].x_m.max(band.x_m)).max(0.0);
    let overlap_y = (p[2].y_m.min(band.y_m + band.depth_m) - p[0].y_m.max(band.y_m)).max(0.0);
    let overlap_x = if overlap_x <= TOLERANCE_M {
        0.0
    } else {
        overlap_x
    };
    let overlap_y = if overlap_y <= TOLERANCE_M {
        0.0
    } else {
        overlap_y
    };
    let measurement = Measurement {
        footprint_m2: (p[1].x_m - p[0].x_m) * (p[2].y_m - p[0].y_m),
        overlap_m2: overlap_x * overlap_y,
        threshold_m: p[4].z_m,
        ground_m: p[0].z_m,
        conflict: overlap_x > 0.0 && overlap_y > 0.0,
        intersection: (overlap_x > 0.0 && overlap_y > 0.0).then_some(Band {
            x_m: p[0].x_m.max(band.x_m),
            y_m: p[0].y_m.max(band.y_m),
            width_m: overlap_x,
            depth_m: overlap_y,
        }),
    };
    if !measurement.footprint_m2.is_finite() || !measurement.overlap_m2.is_finite() {
        return Err(EditError::InvalidInput);
    }
    *active = candidate;
    Ok(measurement)
}

/// Generate a closed rectangular deck mesh, rejecting degenerate or non-finite geometry.
pub fn deck_mesh(deck: Deck) -> Result<DeckMesh, EditError> {
    if ![
        deck.x_m,
        deck.y_m,
        deck.width_m,
        deck.depth_m,
        deck.height_m,
    ]
    .iter()
    .all(|v| v.is_finite())
        || deck.width_m <= TOLERANCE_M
        || deck.depth_m <= TOLERANCE_M
        || deck.height_m <= TOLERANCE_M
    {
        return Err(EditError::InvalidInput);
    }
    let x1 = deck.x_m + deck.width_m;
    let y1 = deck.y_m + deck.depth_m;
    if !x1.is_finite() || !y1.is_finite() || x1 <= deck.x_m || y1 <= deck.y_m {
        return Err(EditError::InvalidInput);
    }
    let p = |x_m, y_m, z_m| Point3 { x_m, y_m, z_m };
    Ok(DeckMesh {
        vertices: [
            p(deck.x_m, deck.y_m, 0.0),
            p(x1, deck.y_m, 0.0),
            p(x1, y1, 0.0),
            p(deck.x_m, y1, 0.0),
            p(deck.x_m, deck.y_m, deck.height_m),
            p(x1, deck.y_m, deck.height_m),
            p(x1, y1, deck.height_m),
            p(deck.x_m, y1, deck.height_m),
        ],
        faces: [
            [0, 3, 2, 1],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [1, 2, 6, 5],
            [2, 3, 7, 6],
            [3, 0, 4, 7],
        ],
    })
}
