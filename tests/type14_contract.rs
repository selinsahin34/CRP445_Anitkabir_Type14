use crp445_studio_starter::square::{
    Band, Deck, DeckState, EditError, Placement, Site, apply_deck, apply_on_site,
    compare_placements, deck_mesh,
};

#[test]
fn placement_recommendation_requires_matched_in_bounds_options() {
    let (deck, band) = k1();
    let site = Site {
        width_m: 72.0,
        depth_m: 48.0,
    };
    let a = Placement { deck, band };
    let b = Placement {
        deck: Deck { y_m: 27.0, ..deck },
        band,
    };
    let compare = |placements: [Placement; 2]| {
        let reviews = placements.map(|placement| {
            let mut state = DeckState {
                id: "test-deck".into(),
                deck: placement.deck,
            };
            apply_on_site(&mut state, placement.deck, placement.band, site).unwrap()
        });
        compare_placements(placements, reviews, site)
    };
    let matched = compare([a, b]);
    assert!(matched.can_freeze);
    assert_eq!(matched.lower_overlap, Some(1));
    assert_eq!(compare([b, b]).lower_overlap, None);

    let taller = Placement {
        deck: Deck {
            height_m: 0.45,
            ..b.deck
        },
        ..b
    };
    let unmatched = compare([a, taller]);
    assert!(!unmatched.same_deck_size);
    assert_eq!(unmatched.lower_overlap, None);

    let shifted = Placement {
        band: Band { y_m: 22.0, ..band },
        ..b
    };
    assert!(!compare([a, shifted]).same_band);
    assert_eq!(compare([a, shifted]).lower_overlap, None);

    let draft = Placement {
        deck: Deck {
            x_m: 70.0,
            ..b.deck
        },
        ..b
    };
    assert!(!compare([a, draft]).can_freeze);
    assert_eq!(compare([a, draft]).lower_overlap, None);
}

fn k1() -> (Deck, Band) {
    (
        Deck {
            x_m: 0.0,
            y_m: 19.0,
            width_m: 24.0,
            depth_m: 10.0,
            height_m: 0.15,
        },
        Band {
            x_m: 0.0,
            y_m: 21.0,
            width_m: 72.0,
            depth_m: 6.0,
        },
    )
}

#[test]
fn k1_and_route_edge_live_edit() {
    let (mut a, band) = k1();
    let b = a;
    let original = a;
    let result = apply_deck(&mut a, original, band).expect("K1 valid edit must be supported");
    assert_eq!(result.footprint_m2, 240.0);
    assert_eq!(result.overlap_m2, 144.0);
    assert!(result.conflict);
    let moved = Deck { y_m: 27.0, ..a };
    let result = apply_deck(&mut a, moved, band).expect("edge-contact edit must be supported");
    assert_eq!(result.overlap_m2, 0.0);
    assert!(!result.conflict);
    assert_eq!(a.y_m, 27.0);
    assert_eq!(b, original);
}

#[test]
fn authored_boundary_perturbations() {
    let band = Band {
        x_m: 0.0,
        y_m: 0.0,
        width_m: 20.0,
        depth_m: 5.0,
    };
    let mut a = Deck {
        x_m: 1.0,
        y_m: -2.0,
        width_m: 8.0,
        depth_m: 2.0,
        height_m: 0.15,
    };
    let contact = a;
    let result = apply_deck(&mut a, contact, band).expect("contact must be supported");
    assert_eq!(result.overlap_m2, 0.0);
    assert!(!result.conflict);
    let inside = Deck {
        y_m: -1.95,
        ..contact
    };
    let result = apply_deck(&mut a, inside, band).expect("inside perturbation must be supported");
    assert!((result.overlap_m2 - 0.40).abs() < 1e-9);
    assert!(result.conflict);
    let outside = Deck {
        y_m: -2.05,
        ..contact
    };
    let result = apply_deck(&mut a, outside, band).expect("outside perturbation must be supported");
    assert_eq!(result.overlap_m2, 0.0);
    assert!(!result.conflict);
}

#[test]
fn invalid_width_does_not_replace_valid_deck() {
    let (mut a, band) = k1();
    let valid = a;
    apply_deck(&mut a, valid, band).expect("valid baseline must be supported");
    let invalid = Deck {
        width_m: -1.0,
        ..valid
    };
    assert_eq!(
        apply_deck(&mut a, invalid, band),
        Err(EditError::InvalidInput)
    );
    assert_eq!(a, valid);
}

#[test]
fn height_edit_preserves_overlap_and_ground() {
    let (mut a, band) = k1();
    let baseline = a;
    let low = apply_deck(&mut a, baseline, band).expect("low deck must be supported");
    let raised = Deck {
        height_m: 0.45,
        ..a
    };
    let high = apply_deck(&mut a, raised, band).expect("raised deck must be supported");
    assert!((high.threshold_m - low.threshold_m - 0.30).abs() < 1e-9);
    assert_eq!(high.ground_m, low.ground_m);
    assert_eq!(high.overlap_m2, low.overlap_m2);
    assert_eq!(a.height_m, 0.45);
    let impossible = Deck {
        height_m: -1.0,
        ..a
    };
    assert_eq!(
        apply_deck(&mut a, impossible, band),
        Err(EditError::InvalidInput)
    );
    assert_eq!(a.height_m, 0.45);
}

#[test]
fn mesh_height_changes_faces_are_valid_and_degenerate_inputs_rejected() {
    let (deck, _) = k1();
    let low = deck_mesh(deck).unwrap();
    let high = deck_mesh(Deck {
        height_m: 0.45,
        ..deck
    })
    .unwrap();
    assert_ne!(low.vertices[4].z_m, high.vertices[4].z_m);
    assert_eq!(low.vertices[0], high.vertices[0]);
    assert!(
        high.faces
            .iter()
            .flatten()
            .all(|index| *index < high.vertices.len())
    );
    assert!(
        high.vertices
            .iter()
            .all(|p| p.x_m.is_finite() && p.y_m.is_finite() && p.z_m.is_finite())
    );
    assert_eq!(
        deck_mesh(Deck {
            width_m: 0.0,
            ..deck
        }),
        Err(EditError::InvalidInput)
    );
    assert_eq!(
        deck_mesh(Deck {
            height_m: f64::NAN,
            ..deck
        }),
        Err(EditError::InvalidInput)
    );
}

#[test]
fn site_edge_is_valid_outside_is_draft_and_bad_input_is_atomic() {
    let (deck, band) = k1();
    let site = Site {
        width_m: 72.0,
        depth_m: 48.0,
    };
    let mut active = DeckState {
        id: "event-a".into(),
        deck,
    };
    let other = DeckState {
        id: "event-b".into(),
        deck,
    };
    let edge = Deck { x_m: 48.0, ..deck };
    assert!(
        !apply_on_site(&mut active, edge, band, site)
            .unwrap()
            .outside_site
    );
    let outside = Deck { x_m: 48.05, ..deck };
    assert!(
        apply_on_site(&mut active, outside, band, site)
            .unwrap()
            .outside_site
    );
    let invalid = Deck {
        width_m: -1.0,
        ..outside
    };
    assert_eq!(
        apply_on_site(&mut active, invalid, band, site),
        Err(EditError::InvalidInput)
    );
    assert_eq!(active.deck, outside);
    assert_eq!(active.id, "event-a");
    assert_eq!(other.deck, deck);
}
