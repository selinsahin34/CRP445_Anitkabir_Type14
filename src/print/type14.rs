use super::*;
use crate::square::{self, Band, Point3, SEATS, TEACHING_SITE, TREES};
use crate::square_project::EvaluatedProject;

const GROUND: [f32; 3] = [0.89, 0.92, 0.87];
const ROUTE: [f32; 3] = [0.55, 0.73, 0.83];
const CONFLICT: [f32; 3] = [0.65, 0.16, 0.15];
const SEAT: [f32; 3] = [0.47, 0.31, 0.22];

fn polygon(c: &mut Content, points: [[f32; 2]; 4], color: [f32; 3]) {
    fill(c, color);
    c.move_to(points[0][0], y(points[0][1]));
    for [x, top] in points.into_iter().skip(1) {
        c.line_to(x, y(top));
    }
    c.close_path().fill_nonzero();
}

fn corners(band: Band, z_m: f64) -> [Point3; 4] {
    let (x, y) = (band.x_m, band.y_m);
    let (right, end) = (x + band.width_m, y + band.depth_m);
    [(x, y), (right, y), (right, end), (x, end)].map(|(x_m, y_m)| Point3 { x_m, y_m, z_m })
}

fn hatch(c: &mut Content, points: [[f32; 2]; 4]) {
    c.save_state();
    c.move_to(points[0][0], y(points[0][1]));
    for [x, top] in points.into_iter().skip(1) {
        c.line_to(x, y(top));
    }
    c.close_path().clip_nonzero().end_path();
    let xs = points.map(|p| p[0]);
    let ys = points.map(|p| p[1]);
    let left = xs.into_iter().fold(f32::INFINITY, f32::min);
    let right = xs.into_iter().fold(f32::NEG_INFINITY, f32::max);
    let top = ys.into_iter().fold(f32::INFINITY, f32::min);
    let bottom = ys.into_iter().fold(f32::NEG_INFINITY, f32::max);
    let span = bottom - top;
    let count = ((right - left + span) / 5.0).ceil() as usize;
    for i in 0..=count {
        let x = left + 5.0 * i as f32;
        rule(c, [x, top], [x - span, bottom], CONFLICT, 0.8);
    }
    c.restore_state();
}

fn ground() -> Band {
    Band {
        x_m: 0.0,
        y_m: 0.0,
        width_m: TEACHING_SITE.width_m,
        depth_m: TEACHING_SITE.depth_m,
    }
}

fn comparison(study: &EvaluatedProject<'_>) -> Content {
    let mut c = Content::new();
    let selected = &study.project.selected_variant;
    let schema = &study.project.schema;
    base(
        &mut c,
        "01 / 02",
        "Centre and edge",
        &format!("K1 classroom geometry  /  Selected Variant {selected}  /  {schema}"),
    );
    let view = study.project.view;
    let (sine, cosine) = view.azimuth.to_radians().sin_cos();
    let (rise, fall) = view.elevation.to_radians().sin_cos();
    let max_z = study
        .reviews
        .iter()
        .map(|review| review.measurement.threshold_m)
        .fold(0.0, f64::max);
    let magnification = 230.0 / (max_z * fall + 46.0);
    for (index, left) in [55., 625.].into_iter().enumerate() {
        let variant = &study.project.variants[index];
        let measurement = study.reviews[index].measurement;
        let mesh = &study.meshes[index];
        let project = |p: Point3| {
            let x = p.x_m - 36.0;
            let y = p.y_m - 24.0;
            let r = x * sine + y * cosine;
            [
                left + 255.0 + ((x * cosine - y * sine) * magnification) as f32,
                479.0 + ((r * rise - p.z_m * fall) * magnification) as f32,
            ]
        };
        box_(&mut c, [left, 223., 510., 510.], PAPER);
        let draw_patch =
            |c: &mut Content, band, z, color| polygon(c, corners(band, z).map(project), color);
        draw_patch(&mut c, ground(), 0.0, GROUND);
        draw_patch(&mut c, variant.placement.band, 0.0, ROUTE);
        for seat in SEATS {
            draw_patch(&mut c, seat, 0.0, SEAT);
        }
        let depth = |p: Point3| (p.x_m * sine + p.y_m * cosine) * fall + p.z_m * rise;
        let mut faces = [1, 2, 3, 4, 5];
        faces.sort_by(|&a, &b| {
            let sum = |index: usize| {
                mesh.faces[index]
                    .iter()
                    .map(|&v| depth(mesh.vertices[v]) / 4.0)
                    .sum::<f64>()
            };
            sum(a).total_cmp(&sum(b))
        });
        for index in faces {
            let points = mesh.faces[index].map(|v| project(mesh.vertices[v]));
            polygon(&mut c, points, if index == 1 { GREEN } else { SCALE_BAR });
        }
        if let Some(overlap) = measurement.intersection {
            hatch(
                &mut c,
                corners(overlap, measurement.threshold_m).map(project),
            );
        }
        for [x_m, y_m] in TREES {
            let [x, top] = project(Point3 { x_m, y_m, z_m: 0.0 });
            box_(&mut c, [x - 3., top - 7., 6., 7.], GREEN);
        }
        text(
            &mut c,
            left,
            206.,
            19.,
            true,
            INK,
            &format!("Variant {}  /  {}", variant.id, variant.object_id),
        );
        text(
            &mut c,
            left + 16.,
            705.,
            13.,
            true,
            INK,
            &format!(
                "Overlap {:.2} m²  /  Deck {:.2} m²",
                measurement.overlap_m2, measurement.footprint_m2
            ),
        );
    }
    text(
        &mut c,
        55.,
        765.,
        12.,
        false,
        SUB,
        &format!(
            "Common camera: azimuth {:.0}°, elevation {:.0}°  /  Blue: route  /  Hatching: plan overlap",
            view.azimuth, view.elevation
        ),
    );
    c
}

fn technical(study: &EvaluatedProject<'_>) -> Content {
    let mut c = Content::new();
    let active = study.active;
    let variant = &study.project.variants[active];
    let deck = variant.placement.deck;
    let band = variant.placement.band;
    let mesh = &study.meshes[active];
    let measurement = study.reviews[active].measurement;
    let section = square::drawing_section(mesh, band);
    let title = format!(
        "Variant {}  /  {}  /  {}",
        variant.id, variant.object_id, study.project.schema
    );
    base(&mut c, "02 / 02", "Circulation plan and section", &title);
    let scale = 4.0 * PT_PER_MM; // 1:250, printed at actual size.
    let px = 96.0;
    let x = |value: f64| px + value as f32 * scale;
    let top = |value: f64| 190.0 + value as f32 * scale;
    let project = |p: Point3| [x(p.x_m), top(p.y_m)];
    polygon(&mut c, corners(ground(), 0.0).map(project), GROUND);
    polygon(&mut c, corners(band, 0.0).map(project), ROUTE);
    for seat in SEATS {
        polygon(&mut c, corners(seat, 0.0).map(project), SEAT);
    }
    for [tx, ty] in TREES {
        box_(&mut c, [x(tx) - 4., top(ty) - 4., 8., 8.], GREEN);
    }
    polygon(
        &mut c,
        [0, 1, 2, 3].map(|i| project(mesh.vertices[i])),
        GREEN,
    );
    if let Some(overlap) = measurement.intersection {
        hatch(&mut c, corners(overlap, 0.0).map(project));
    }
    let cut = top(section.y_m);
    rule(&mut c, [px, cut], [x(72.0), cut], INK, 0.65);
    text(&mut c, px - 18., cut + 4., 11., true, INK, "A");
    text(&mut c, x(72.0) + 7., cut + 4., 11., true, INK, "A'");
    text(&mut c, px, top(band.y_m) - 6., 10., true, INK, "Entrance 1");
    text(
        &mut c,
        x(72.0) - 67.,
        top(band.y_m) - 6.,
        10.,
        true,
        INK,
        "Entrance 2",
    );
    let dim_y = top(48.0) + 22.;
    let (left, right) = (x(mesh.vertices[0].x_m), x(mesh.vertices[1].x_m));
    rule(&mut c, [left, dim_y], [right, dim_y], INK, 0.75);
    tick(&mut c, left, dim_y);
    tick(&mut c, right, dim_y);
    text(
        &mut c,
        left,
        dim_y + 14.,
        11.,
        true,
        INK,
        &format!("Deck width {:.2} m", deck.width_m),
    );
    let bar_y = 767.;
    c.begin_marked_content(Name(b"CRP445ScaleBar"));
    rule(&mut c, [px, bar_y], [x(10.0), bar_y], SCALE_BAR, 1.2);
    c.end_marked_content();
    tick(&mut c, px, bar_y);
    tick(&mut c, x(10.0), bar_y);
    text(
        &mut c,
        px,
        bar_y + 19.,
        11.,
        true,
        INK,
        "10 m scale bar  /  Scale 1:250  /  Units: m",
    );

    let panel = 960.;
    text(&mut c, panel, 221., 15., true, INK, "Section A-A'");
    for (row, label) in [
        format!("Trace Y = {:.2} m, looking +Y", section.y_m),
        format!("Deck {:.2} m²", measurement.footprint_m2),
        format!("Overlap {:.2} m²", measurement.overlap_m2),
        format!("Datum Z = {:.2} m", measurement.ground_m),
        format!(
            "XYZ Z range: {:.2} to {:.2} m",
            measurement.ground_m, measurement.threshold_m
        ),
    ]
    .into_iter()
    .enumerate()
    {
        text(
            &mut c,
            panel,
            245. + row as f32 * 20.,
            11.,
            false,
            INK,
            &label,
        );
    }
    text(
        &mut c,
        panel,
        372.,
        10.,
        true,
        SUB,
        "K1 classroom assumption",
    );
    text(
        &mut c,
        panel,
        388.,
        10.,
        false,
        SUB,
        "Entrances are illustrative",
    );
    text(
        &mut c,
        panel,
        404.,
        10.,
        false,
        SUB,
        "Geographic north unverified",
    );
    let datum = 526.;
    let profile_scale = f64::from(0.8 * PT_PER_MM);
    let vertical_scale = (10.0 * profile_scale).min(76.0 / measurement.threshold_m);
    let sx = |value: f64| panel + value as f32 * profile_scale as f32;
    rule(&mut c, [sx(0.0), datum], [sx(72.0), datum], INK, 0.75);
    if let Some(cut_deck) = section.deck {
        let height = (cut_deck[2].z_m * vertical_scale) as f32;
        let start = sx(cut_deck[0].x_m);
        let end = sx(cut_deck[1].x_m);
        box_(&mut c, [start, datum - height, end - start, height], GREEN);
        c.begin_marked_content(Name(b"CRP445SectionHeight"));
        rule(&mut c, [end, datum], [end, datum - height], INK, 0.75);
        c.end_marked_content();
        text(
            &mut c,
            panel,
            datum - 85.,
            10.,
            false,
            INK,
            &format!("Threshold +{:.2} m", measurement.threshold_m),
        );
    } else {
        text(
            &mut c,
            panel,
            datum - 20.,
            10.,
            false,
            INK,
            "Deck outside cut",
        );
    }
    text(
        &mut c,
        panel,
        datum + 18.,
        10.,
        false,
        SUB,
        "1  /  0 m           2  /  72 m",
    );
    text(
        &mut c,
        panel,
        datum + 36.,
        10.,
        false,
        SUB,
        &format!(
            "Profile 1:1250  /  vertical factor {:.2}",
            vertical_scale / profile_scale
        ),
    );
    text(
        &mut c,
        panel,
        746.,
        10.,
        false,
        SUB,
        "Local +X right  /  +Y down",
    );
    c
}

pub fn export(study: &EvaluatedProject<'_>) -> Result<Vec<u8>, &'static str> {
    study.require_accepted()?;
    finish_atlas(comparison(study), technical(study))
}
