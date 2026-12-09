use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use crp445_studio_starter::{
    Project, Review, import_project, locale, print, review, scene3d, square,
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

async fn square_edit(Json(request): Json<SquareRequest>) -> Response {
    let mut state = square::DeckState {
        id: request.id,
        deck: request.previous,
    };
    match square::apply_on_site(&mut state, request.candidate, request.band, request.site) {
        Ok(review) => match square::deck_mesh(state.deck) {
            Ok(mesh) => {
                let section = square::drawing_section(&mesh, request.band);
                Json(SquareReply {
                    review,
                    mesh,
                    section,
                    trees: [[8.0, 7.0], [60.0, 39.0]],
                    seats: [
                        square::Band {
                            x_m: 10.0,
                            y_m: 15.0,
                            width_m: 4.0,
                            depth_m: 1.0,
                        },
                        square::Band {
                            x_m: 55.0,
                            y_m: 33.0,
                            width_m: 4.0,
                            depth_m: 1.0,
                        },
                    ],
                })
                .into_response()
            }
            Err(_) => refused("Invalid deck geometry."),
        },
        Err(_) => refused("Invalid dimensions or coordinates; previous deck retained."),
    }
}

fn refused(message: &'static str) -> Response {
    (StatusCode::UNPROCESSABLE_ENTITY, message).into_response()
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
