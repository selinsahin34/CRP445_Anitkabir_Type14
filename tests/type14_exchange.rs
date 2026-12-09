use crp445_studio_starter::{print, square_project};
use serde_json::{Value, json};

fn teaching_project() -> Value {
    let band = json!({"x_m":0,"y_m":21,"width_m":72,"depth_m":6});
    let placement = |y_m| json!({"deck":{"x_m":24,"y_m":y_m,"width_m":24,"depth_m":10,"height_m":0.15},"band":band});
    json!({
        "schema":square_project::SCHEMA, "units":"m",
        "site":{"id":"K1","source":square_project::SOURCE,"width_m":72,"depth_m":48,"datum_m":0},
        "variants":[{"id":"A","object_id":"event-a","placement":placement(19)},
                    {"id":"B","object_id":"event-b","placement":placement(27)}],
        "selected_variant":"A", "view":{"azimuth":-35,"elevation":35}
    })
}

#[test]
fn round_trip_retains_ids_and_rejects_invalid_projects() {
    let fixture = teaching_project();
    let project: square_project::Project = serde_json::from_value(fixture.clone()).unwrap();
    let saved = serde_json::to_vec(&project).unwrap();
    let copy: square_project::Project = serde_json::from_slice(&saved).unwrap();
    let study = copy.evaluate().unwrap();
    assert_eq!(study.project.variants[0].object_id, "event-a");
    assert_eq!(study.project.variants[1].object_id, "event-b");
    assert_eq!(study.reviews[0].measurement.overlap_m2, 144.0);
    assert_eq!(study.reviews[1].measurement.overlap_m2, 0.0);
    for (key, invalid) in [
        ("units", "ft"),
        ("schema", "unknown"),
        ("selected_variant", "C"),
    ] {
        let mut candidate = fixture.clone();
        candidate[key] = json!(invalid);
        let project: square_project::Project = serde_json::from_value(candidate).unwrap();
        assert!(project.evaluate().is_err());
    }
    let mut duplicate = fixture;
    duplicate["variants"][1]["object_id"] = json!("event-a");
    let project: square_project::Project = serde_json::from_value(duplicate).unwrap();
    assert!(project.evaluate().is_err());
}

#[test]
fn accepted_exports_follow_selection_and_drafts_do_not_export() {
    let mut project: square_project::Project = serde_json::from_value(teaching_project()).unwrap();
    let a = project.evaluate().unwrap();
    let first = print::type14::export(&a).unwrap();
    assert!(first.starts_with(b"%PDF-"));
    assert!(first.windows(10).any(|bytes| bytes == b"/FontFile2"));
    let scene_a = a.scene().unwrap();
    assert_eq!(scene_a["objects"][0]["id"], "event-a");
    assert_eq!(scene_a["project_schema"], square_project::SCHEMA);

    project.selected_variant = "B".into();
    project.variants[1].placement.deck.height_m = 0.45;
    let b = project.evaluate().unwrap();
    assert_ne!(first, print::type14::export(&b).unwrap());
    assert_eq!(b.scene().unwrap()["objects"][0]["vertices"][4][2], 0.45);
    project.variants[0].placement.deck.x_m = 70.0;
    let saved_draft = serde_json::to_vec(&project).unwrap();
    let reopened: square_project::Project = serde_json::from_slice(&saved_draft).unwrap();
    let draft = reopened.evaluate().unwrap();
    assert_eq!(reopened.selected_variant, "B");
    assert_eq!(reopened.variants[0].placement.deck.x_m, 70.0);
    assert!(draft.reviews[0].outside_site);
    assert!(draft.scene().is_err());
    assert!(print::type14::export(&draft).is_err());
    assert_eq!(
        square_project::k1_exchange().unwrap()["quantities"][0]["value"],
        144.0
    );
}

#[test]
fn fabricated_faces_and_unsupported_geometry_are_rejected() {
    let mut forged = teaching_project();
    forged["variants"][0]["placement"]["deck"]["faces"] = json!([[0, 1, 99]]);
    assert!(serde_json::from_value::<square_project::Project>(forged).is_err());

    let mut flat = teaching_project();
    flat["variants"][0]["placement"]["deck"]["height_m"] = json!(0);
    let project: square_project::Project = serde_json::from_value(flat).unwrap();
    assert!(project.evaluate().is_err());
}
