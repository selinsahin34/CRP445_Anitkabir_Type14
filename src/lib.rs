pub mod locale;
pub mod print;
pub mod scene3d;
pub mod square;
pub mod square_project;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt::Write;

pub const SCHEMA: &str = "crp445.studio-starter/2";
const LEGACY_SCHEMA: &str = "crp445.studio-starter/1";
const TOLERANCE_M: f64 = 1e-7;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub schema: String,
    pub units: String,
    pub site: Site,
    pub variants: [Variant; 2],
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub study_note: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub width_m: f64,
    pub depth_m: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    pub id: VariantId,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum VariantId {
    A,
    B,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub id: u8,
    pub x_m: f64,
    pub y_m: f64,
    pub width_m: f64,
    pub depth_m: f64,
    pub floors: u8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyProject {
    schema: String,
    site: Site,
    variants: [LegacyBlock; 2],
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyBlock {
    x_m: f64,
    y_m: f64,
    width_m: f64,
    depth_m: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Review {
    pub active: usize,
    pub assessments: [Assessment; 2],
    pub view_box: [f64; 4],
    pub drawing: String,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Assessment {
    pub valid: bool,
    pub total_footprint_m2: Option<f64>,
    pub total_floor_area_m2: Option<f64>,
    pub issues: Vec<Issue>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Issue {
    Outside { block: u8 },
    Overlap { block: u8, other: u8 },
}

impl Default for Project {
    fn default() -> Self {
        let west = Block {
            id: 1,
            x_m: 6.0,
            y_m: 8.0,
            width_m: 22.0,
            depth_m: 10.0,
            floors: 4,
        };
        Self {
            schema: SCHEMA.into(),
            units: "m".into(),
            study_note: String::new(),
            site: Site {
                width_m: 60.0,
                depth_m: 40.0,
            },
            variants: [
                Variant {
                    id: VariantId::A,
                    blocks: vec![west.clone()],
                },
                Variant {
                    id: VariantId::B,
                    blocks: vec![Block {
                        x_m: 29.0,
                        y_m: 19.0,
                        ..west
                    }],
                },
            ],
        }
    }
}

/// Migrate the previously distributed rectangular v1 projects without changing
/// their geometry. Their floor count was absent, so the migration uses one floor.
pub fn import_project(value: Value) -> Result<Project, &'static str> {
    let project = match value.get("schema").and_then(Value::as_str) {
        Some(SCHEMA) => serde_json::from_value(value).map_err(|_| "Invalid v2 project fields.")?,
        Some(LEGACY_SCHEMA) => {
            let legacy: LegacyProject =
                serde_json::from_value(value).map_err(|_| "Invalid legacy project fields.")?;
            debug_assert_eq!(legacy.schema, LEGACY_SCHEMA);
            let [a, b] = legacy.variants;
            let migrate = |id, old: LegacyBlock| Variant {
                id,
                blocks: vec![Block {
                    id: 1,
                    x_m: old.x_m,
                    y_m: old.y_m,
                    width_m: old.width_m,
                    depth_m: old.depth_m,
                    floors: 1,
                }],
            };
            Project {
                schema: SCHEMA.into(),
                units: "m".into(),
                site: legacy.site,
                study_note: String::new(),
                variants: [migrate(VariantId::A, a), migrate(VariantId::B, b)],
            }
        }
        _ => return Err("Unsupported project schema; the open project was kept."),
    };
    validate(&project)?;
    Ok(project)
}

fn bounded(value: f64, min: f64, max: f64) -> bool {
    value.is_finite() && (min..=max).contains(&value)
}

pub fn validate(project: &Project) -> Result<(), &'static str> {
    print::validate_note(&project.study_note)?;
    if project.schema != SCHEMA || project.units != "m" {
        return Err("Use the v2 project schema and metre units.");
    }
    if !(bounded(project.site.width_m, 1.0, 500.0) && bounded(project.site.depth_m, 1.0, 500.0)) {
        return Err("Site sides must be between 1 and 500 metres.");
    }
    if project.variants[0].id != VariantId::A || project.variants[1].id != VariantId::B {
        return Err("The project must contain stable A and B alternatives.");
    }
    for variant in &project.variants {
        if variant.blocks.is_empty() || variant.blocks.len() > 8 {
            return Err("Keep between one and eight masses per alternative.");
        }
        let mut seen = [false; 256];
        for block in &variant.blocks {
            if block.id == 0 || std::mem::replace(&mut seen[usize::from(block.id)], true) {
                return Err("Mass identifiers must be non-zero and unique within an alternative.");
            }
            if !(bounded(block.width_m, 1.0, 500.0)
                && bounded(block.depth_m, 1.0, 500.0)
                && bounded(block.x_m, -500.0, 500.0)
                && bounded(block.y_m, -500.0, 500.0)
                && (1..=40).contains(&block.floors))
            {
                return Err(
                    "Enter finite metre values in range and a whole floor count from 1 to 40.",
                );
            }
        }
    }
    Ok(())
}

fn assess(site: &Site, variant: &Variant) -> Assessment {
    let mut issues = Vec::new();
    let mut footprint = 0.0;
    let mut gross = 0.0;
    for (index, block) in variant.blocks.iter().enumerate() {
        let right = block.x_m + block.width_m;
        let bottom = block.y_m + block.depth_m;
        if block.x_m < -TOLERANCE_M
            || block.y_m < -TOLERANCE_M
            || right > site.width_m + TOLERANCE_M
            || bottom > site.depth_m + TOLERANCE_M
        {
            issues.push(Issue::Outside { block: block.id });
        }
        for other in &variant.blocks[..index] {
            let overlap_x = right.min(other.x_m + other.width_m) - block.x_m.max(other.x_m);
            let overlap_y = bottom.min(other.y_m + other.depth_m) - block.y_m.max(other.y_m);
            if overlap_x > TOLERANCE_M && overlap_y > TOLERANCE_M {
                issues.push(Issue::Overlap {
                    block: block.id,
                    other: other.id,
                });
            }
        }
        let area = block.width_m * block.depth_m;
        footprint += area;
        gross += area * f64::from(block.floors);
    }
    let valid = issues.is_empty();
    Assessment {
        valid,
        total_footprint_m2: valid.then_some(footprint),
        total_floor_area_m2: valid.then_some(gross),
        issues,
    }
}

pub fn review(project: &Project, active: usize) -> Result<Review, &'static str> {
    validate(project)?;
    let variant = project.variants.get(active).ok_or("Unknown alternative.")?;
    let assessments = project
        .variants
        .each_ref()
        .map(|item| assess(&project.site, item));
    let (mut x0, mut y0, mut x1, mut y1) =
        (0.0_f64, 0.0_f64, project.site.width_m, project.site.depth_m);
    for block in project.variants.iter().flat_map(|item| &item.blocks) {
        x0 = x0.min(block.x_m);
        y0 = y0.min(block.y_m);
        x1 = x1.max(block.x_m + block.width_m);
        y1 = y1.max(block.y_m + block.depth_m);
    }
    let pad = ((x1 - x0).max(y1 - y0) * 0.095).max(4.0);
    let view = [x0 - pad, y0 - pad, x1 - x0 + 2.0 * pad, y1 - y0 + 2.0 * pad];
    let drawing = svg(&project.site, variant, &assessments[active], view);
    Ok(Review {
        active,
        assessments,
        view_box: view,
        drawing,
    })
}

fn svg(site: &Site, variant: &Variant, assessment: &Assessment, view: [f64; 4]) -> String {
    let [x, y, width, height] = view;
    let Site {
        width_m: w,
        depth_m: d,
    } = site;
    let step = if *w >= 20.0 { 5.0 } else { 1.0 };
    let mut body = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x} {y} {width} {height}" role="img" aria-label="Measured classroom site and masses">
<defs><pattern id="grid" width="{step}" height="{step}" patternUnits="userSpaceOnUse"><path d="M {step} 0 H 0 V {step}" fill="none" stroke="#ccdbd5" stroke-width=".10"/></pattern></defs>
<rect x="{x}" y="{y}" width="{width}" height="{height}" fill="#e7eee9"/>
<rect width="{w}" height="{d}" fill="#f9faf4" stroke="#365a50" stroke-width=".28"/>
<rect width="{w}" height="{d}" fill="url(#grid)"/>
<path d="M 0,-1.9 H {step} M 0,-2.4 v 1 M {step},-2.4 v 1" stroke="#294a40" stroke-width=".17"/>
<text x="0" y="-3.05" fill="#294a40" font-family="sans-serif" font-size="1.3">{step} m</text>"##
    );
    for block in &variant.blocks {
        let flagged = assessment.issues.iter().any(|issue| match issue {
            Issue::Outside { block: id } => *id == block.id,
            Issue::Overlap { block: id, other } => *id == block.id || *other == block.id,
        });
        let fill = if flagged { "#9a5742" } else { "#396454" };
        let _ = write!(
            body,
            r##"<rect x="{x}" y="{y}" width="{w}" height="{d}" rx=".28" fill="{fill}" stroke="#294b3d" stroke-width=".19"/><text x="{tx}" y="{ty}" dominant-baseline="middle" text-anchor="middle" fill="#fffef7" font-family="sans-serif" font-size="{size}">M{id}</text>"##,
            x = block.x_m,
            y = block.y_m,
            w = block.width_m,
            d = block.depth_m,
            tx = block.x_m + block.width_m / 2.0,
            ty = block.y_m + block.depth_m / 2.0,
            size = (block.width_m.min(block.depth_m) * 0.27).min(1.8),
            id = block.id
        );
    }
    body.push_str("</svg>");
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alternatives_share_a_view_and_measures_from_rust() {
        let project = Project::default();
        let a = review(&project, 0).expect("A");
        let b = review(&project, 1).expect("B");
        assert_eq!(a.assessments[0].total_floor_area_m2, Some(880.0));
        assert_eq!(a.view_box, b.view_box);
        assert_ne!(a.drawing, b.drawing);
    }

    #[test]
    fn exact_edge_fits_then_excess_blocks_aggregate_without_touching_b() {
        let mut project = Project::default();
        project.variants[0].blocks[0].x_m = 38.0;
        assert!(review(&project, 0).expect("edge").assessments[0].valid);
        project.variants[0].blocks[0].x_m = 38.1;
        let result = review(&project, 0).expect("draft");
        assert_eq!(
            result.assessments[0].issues,
            vec![Issue::Outside { block: 1 }]
        );
        assert_eq!(result.assessments[0].total_floor_area_m2, None);
        assert_eq!(result.assessments[1].total_floor_area_m2, Some(880.0));
    }

    #[test]
    fn shared_edge_is_valid_but_positive_overlap_is_not() {
        let mut project = Project::default();
        let mut second = project.variants[0].blocks[0].clone();
        second.id = 2;
        second.x_m += second.width_m;
        project.variants[0].blocks.push(second);
        assert_eq!(
            review(&project, 0).expect("touch").assessments[0].total_footprint_m2,
            Some(440.0)
        );
        project.variants[0].blocks[1].x_m -= 0.1;
        assert_eq!(
            review(&project, 0).expect("overlap").assessments[0].issues,
            vec![Issue::Overlap { block: 2, other: 1 }]
        );
    }

    #[test]
    fn import_migrates_v1_and_preserves_geometry() {
        let old = serde_json::json!({
            "schema": LEGACY_SCHEMA, "site":{"width_m":60,"depth_m":40},
            "variants":[{"x_m":6,"y_m":8,"width_m":22,"depth_m":10},
                        {"x_m":29,"y_m":19,"width_m":22,"depth_m":10}]
        });
        let project = import_project(old).expect("legacy migration");
        assert_eq!(project.variants[1].blocks[0].x_m, 29.0);
        assert_eq!(project.variants[1].blocks[0].floors, 1);
        assert_eq!(
            import_project(serde_json::to_value(&project).expect("JSON")).expect("v2"),
            project
        );
    }

    #[test]
    fn rejects_wrong_schema_units_dimensions_and_ids() {
        let mut project = Project::default();
        assert!(review(&project, 2).is_err());
        project.site.width_m = f64::NAN;
        assert!(review(&project, 0).is_err());
        project = Project::default();
        let duplicate = project.variants[1].blocks[0].clone();
        project.variants[0].blocks.push(duplicate);
        assert!(review(&project, 0).is_err());
        project = Project::default();
        project.units = "feet".into();
        assert!(review(&project, 0).is_err());
        assert!(import_project(serde_json::json!({"schema":"unknown"})).is_err());
    }
}
