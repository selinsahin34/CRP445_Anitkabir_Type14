use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use crp445_studio_starter::{
    Project, Review, import_project, locale, print, review, scene3d, square, square_project,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RenderRequest {
    project: Project,
    alternative: usize,
    #[serde(default = "initial_azimuth")]
    azimuth: f64,
}

fn initial_azimuth() -> f64 {
    35.0
}

#[derive(Serialize)]
struct RenderReply {
    #[serde(flatten)]
    review: Review,
    volume_drawing: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SquareRequest {
    id: String,
    previous: square::Deck,
    candidate: square::Deck,
    band: square::Band,
    site: square::Site,
}

#[derive(Serialize)]
struct SquareReply {
    review: square::SiteReview,
    mesh: square::DeckMesh,
    section: square::DrawingSection,
    trees: [[f64; 2]; 2],
    seats: [square::Band; 2],
}

fn square_drawing(
    id: String,
    previous: square::Deck,
    placement: square::Placement,
    site: square::Site,
) -> Result<SquareReply, square::EditError> {
    let mut state = square::DeckState { id, deck: previous };
    let review = square::apply_on_site(&mut state, placement.deck, placement.band, site)?;
    let mesh = square::deck_mesh(state.deck)?;
    let section = square::drawing_section(&mesh, placement.band);
    Ok(SquareReply {
        review,
        mesh,
        section,
        trees: square::TREES,
        seats: square::SEATS,
    })
}

async fn square_edit(Json(request): Json<SquareRequest>) -> Response {
    let placement = square::Placement {
        deck: request.candidate,
        band: request.band,
    };
    match square_drawing(request.id, request.previous, placement, request.site) {
        Ok(drawing) => Json(drawing).into_response(),
        Err(_) => refused("Invalid dimensions or coordinates; previous deck retained."),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SquareStudyRequest {
    placements: [square::Placement; 2],
    site: square::Site,
}

#[derive(Serialize)]
struct SquareStudyReply {
    drawings: [SquareReply; 2],
    comparison: square::PlacementComparison,
    existing: SquareExisting,
}

#[derive(Serialize)]
struct SquareExisting {
    site: square::Site,
    band: square::Band,
}

async fn square_study(Json(request): Json<SquareStudyRequest>) -> Response {
    let [a, b] = request.placements;
    let site = request.site;
    let (Ok(a_drawing), Ok(b_drawing)) = (
        square_drawing("event-a".into(), a.deck, a, site),
        square_drawing("event-b".into(), b.deck, b, site),
    ) else {
        return refused("Geçersiz ölçü veya konum. Önceki A/B durumu korundu.");
    };
    let comparison = square::compare_placements(
        request.placements,
        [a_drawing.review, b_drawing.review],
        site,
    );
    Json(SquareStudyReply {
        drawings: [a_drawing, b_drawing],
        comparison,
        existing: SquareExisting {
            site: square::TEACHING_SITE,
            band: square::K1_BAND,
        },
    })
    .into_response()
}

fn refused(message: &'static str) -> Response {
    (StatusCode::UNPROCESSABLE_ENTITY, message).into_response()
}

async fn exchange_type14() -> Response {
    match square_project::k1_exchange() {
        Ok(data) => Json(data).into_response(),
        Err(_) => refused("K1 fixture could not be evaluated."),
    }
}

async fn portable_type14(
    Path(kind): Path<String>,
    Json(project): Json<square_project::Project>,
) -> Response {
    let study = match project.evaluate() {
        Ok(study) => study,
        Err(error) => return refused(error),
    };
    match kind.as_str() {
        "project" => Json(project).into_response(),
        "scene" => match study.scene() {
            Ok(scene) => Json(scene).into_response(),
            Err(error) => refused(error),
        },
        "drawing" => match print::type14::export(&study) {
            Ok(bytes) => (
                [
                    (header::CONTENT_TYPE, "application/pdf"),
                    (
                        header::CONTENT_DISPOSITION,
                        "attachment; filename=drawing.pdf",
                    ),
                ],
                bytes,
            )
                .into_response(),
            Err(error) => refused(error),
        },
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn render(Json(request): Json<RenderRequest>) -> Response {
    let result = review(&request.project, request.alternative).and_then(|review| {
        let volume_drawing = scene3d::svg(&request.project, request.alternative, request.azimuth)?;
        Ok(RenderReply {
            review,
            volume_drawing,
        })
    });
    match result {
        Ok(result) => Json(result).into_response(),
        Err(message) => refused(message),
    }
}

async fn model(Json(request): Json<RenderRequest>) -> Response {
    match scene3d::model(&request.project, request.alternative, true) {
        Ok(result) => Json(result).into_response(),
        Err(message) => refused(message),
    }
}

async fn atlas(Json(request): Json<RenderRequest>) -> Response {
    match print::export(&request.project, request.alternative, request.azimuth) {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, "application/pdf"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=design-atlas.pdf",
                ),
            ],
            bytes,
        )
            .into_response(),
        Err(message) => refused(message),
    }
}

async fn import(Json(value): Json<Value>) -> Response {
    match import_project(value) {
        Ok(result) => Json(result).into_response(),
        Err(message) => (StatusCode::UNPROCESSABLE_ENTITY, message).into_response(),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FeasibilityRequest {
    sale_rate: String,
}

async fn teaching_feasibility(input: Option<Json<FeasibilityRequest>>) -> Response {
    match locale::teaching_fixture(input.as_ref().map(|r| r.sale_rate.as_str())) {
        Ok(result) => Json(result).into_response(),
        Err(message) => refused(message),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../web/index.html")) }),
        )
        .route("/api/example", get(|| async { Json(Project::default()) }))
        .route(
            "/type14",
            get(|| async { Html(include_str!("type14.html")) }),
        )
        .route("/api/type14", post(square_edit))
        .route("/api/type14/study", post(square_study))
        .route("/api/type14/exchange", get(exchange_type14))
        .route("/api/type14/portable/{kind}", post(portable_type14))
        .route("/api/render", post(render))
        .route(
            "/api/feasibility",
            get(teaching_feasibility).post(teaching_feasibility),
        )
        .route("/api/import", post(import))
        .route("/api/model", post(model))
        .route("/api/print", post(atlas))
        .layer(DefaultBodyLimit::max(64 * 1024));
    let port: u16 = std::env::var("CRP445_PORT")
        .ok()
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(7431);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!("CRP445 studio starter: http://{}/", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
