//! Portable Type 14 teaching projects and their Rust-derived exchange records.

use crate::square::{
    self, Band, Deck, DeckMesh, DeckState, Placement, Site, SiteReview, TEACHING_SITE,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const SCHEMA: &str = "crp445.studio.14/1";
pub const SOURCE: &str = "CRP445 Type 14 K1 classroom assumption";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StudySite {
    pub id: String,
    pub source: String,
    pub width_m: f64,
    pub depth_m: f64,
    pub datum_m: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    pub id: String,
    pub object_id: String,
    pub placement: Placement,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub azimuth: f64,
    pub elevation: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub schema: String,
    pub units: String,
    pub site: StudySite,
    pub variants: [Variant; 2],
    pub selected_variant: String,
    pub view: View,
}

pub struct EvaluatedProject<'a> {
    pub project: &'a Project,
    pub active: usize,
    pub reviews: [SiteReview; 2],
    pub meshes: [DeckMesh; 2],
}

impl Project {
    pub fn evaluate(&self) -> Result<EvaluatedProject<'_>, &'static str> {
        if self.schema != SCHEMA || self.units != "m" {
            return Err("Unsupported Type 14 schema or units.");
        }
        if self.site.id != "K1"
            || self.site.source != SOURCE
            || self.site.width_m != TEACHING_SITE.width_m
            || self.site.depth_m != TEACHING_SITE.depth_m
            || self.site.datum_m != 0.0
        {
            return Err("Unsupported teaching site or vertical datum.");
        }
        if !(-180.0..=180.0).contains(&self.view.azimuth)
            || !(10.0..=85.0).contains(&self.view.elevation)
        {
            return Err("Invalid view angles.");
        }
        let active = match self.selected_variant.as_str() {
            "A" => 0,
            "B" => 1,
            _ => return Err("Invalid selected variant."),
        };
        let evaluate_variant = |index: usize, id: &str, object_id: &str| {
            let variant = &self.variants[index];
            if variant.id != id || variant.object_id != object_id {
                return Err("Invalid or duplicate Type 14 variant/object ID.");
            }
            let Placement { deck, band } = variant.placement;
            let mut state = DeckState {
                id: object_id.into(),
                deck,
            };
            let site = Site {
                width_m: self.site.width_m,
                depth_m: self.site.depth_m,
            };
            let review = square::apply_on_site(&mut state, deck, band, site)
                .map_err(|_| "Invalid Type 14 placement.")?;
            let mesh = square::deck_mesh(state.deck).map_err(|_| "Invalid Type 14 mesh.")?;
            Ok((review, mesh))
        };
        let (a, mesh_a) = evaluate_variant(0, "A", "event-a")?;
        let (b, mesh_b) = evaluate_variant(1, "B", "event-b")?;
        Ok(EvaluatedProject {
            project: self,
            active,
            reviews: [a, b],
            meshes: [mesh_a, mesh_b],
        })
    }
}

impl EvaluatedProject<'_> {
    pub fn require_accepted(&self) -> Result<(), &'static str> {
        let placements = self
            .project
            .variants
            .each_ref()
            .map(|variant| variant.placement);
        if square::compare_placements(placements, self.reviews, TEACHING_SITE).can_freeze {
            Ok(())
        } else {
            Err("Move both decks and walking bands inside the teaching site before exporting.")
        }
    }

    pub fn scene(&self) -> Result<Value, &'static str> {
        self.require_accepted()?;
        let variant = &self.project.variants[self.active];
        let mesh = &self.meshes[self.active];
        let deck_points = mesh.vertices.map(|p| [p.x_m, p.y_m, p.z_m]);
        let mut objects = vec![json!({
            "id": variant.object_id, "vertices": deck_points, "faces": mesh.faces
        })];
        let patch = |id: &str, band: Band| {
            let (x, y) = (band.x_m, band.y_m);
            let (right, end) = (x + band.width_m, y + band.depth_m);
            json!({"id":id, "vertices":[[x,y,0.0],[right,y,0.0],[right,end,0.0],[x,end,0.0]],
                "faces":[[0,1,2,3]]})
        };
        objects.push(patch(
            "teaching-ground",
            Band {
                x_m: 0.0,
                y_m: 0.0,
                width_m: TEACHING_SITE.width_m,
                depth_m: TEACHING_SITE.depth_m,
            },
        ));
        objects.push(patch("walking-band", variant.placement.band));
        if let Some(overlap) = self.reviews[self.active].measurement.intersection {
            objects.push(patch("deck-band-intersection", overlap));
        }
        for (i, seat) in square::SEATS.into_iter().enumerate() {
            objects.push(patch(&format!("teaching-seat-{}", i + 1), seat));
        }
        for (i, [x, y]) in square::TREES.into_iter().enumerate() {
            objects.push(json!({"id": format!("teaching-tree-{}", i + 1),
                "vertices": [[x-1.0,y,0.0],[x,y-1.0,0.0],[x+1.0,y,0.0],[x,y+1.0,0.0]],
                "faces": [[0,1,2,3]]}));
        }
        Ok(
            json!({"schema":"crp445.scene/1", "units":"m", "variant_id":variant.id,
            "project_schema":self.project.schema,
            "site_id":self.project.site.id, "vertical_datum_m":self.project.site.datum_m,
            "objects":objects}),
        )
    }
}

pub fn k1_exchange() -> Result<Value, square::EditError> {
    let mut deck = Deck {
        x_m: 24.0,
        y_m: 19.0,
        width_m: 24.0,
        depth_m: 10.0,
        height_m: 0.15,
    };
    let candidate = deck;
    let band = Band {
        x_m: 0.0,
        y_m: 21.0,
        width_m: 72.0,
        depth_m: 6.0,
    };
    let measurement = square::apply_deck(&mut deck, candidate, band)?;
    Ok(
        json!({"schema":"crp445.studio-exchange/2","producer_type":"14","scenario":"K1",
        "quantities":[{"key":"square.event_overlap_m2","unit":"m2",
            "value":measurement.overlap_m2,"source":SOURCE}]}),
    )
}
