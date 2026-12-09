use crp445_studio_starter::square::{Band, Deck, EditError, apply_deck};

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
