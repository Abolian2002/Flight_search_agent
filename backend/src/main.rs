mod agent;
mod config;
mod error;
mod flight_api;
mod models;
mod search_tool;

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderValue, Method},
    routing::{get, post},
};
use config::AppConfig;
use error::AppError;
use flight_api::FlightSearchClient;
use models::{ChatRequest, ChatResponse, HealthResponse, SearchFlightsRequest};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
struct AppState {
    config: Arc<AppConfig>,
    flights: FlightSearchClient,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    init_tracing();

    let config = Arc::new(AppConfig::from_env()?);
    let state = AppState {
        config: Arc::clone(&config),
        flights: FlightSearchClient::new(Arc::clone(&config)),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/search", post(search_flights))
        .route("/api/chat", post(chat))
        .with_state(state)
        .layer(cors_layer(&config)?)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(config.server_addr).await?;
    tracing::info!("backend listening on http://{}", config.server_addr);
    axum::serve(listener, app).await?;

    Ok(())
}

fn init_tracing() {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,tower_http=info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();
}

fn cors_layer(config: &AppConfig) -> anyhow::Result<CorsLayer> {
    let origin = HeaderValue::from_str(&config.frontend_origin)?;
    Ok(CorsLayer::new()
        .allow_origin(origin)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers(tower_http::cors::Any))
}

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        ok: true,
        demo_mode: state.config.demo_mode,
        model: state.config.openai_model.clone(),
    })
}

async fn search_flights(
    State(state): State<AppState>,
    Json(request): Json<SearchFlightsRequest>,
) -> Result<Json<models::SearchFlightsResponse>, AppError> {
    let response = state.flights.search(request).await?;
    Ok(Json(response))
}

async fn chat(
    State(state): State<AppState>,
    Json(request): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, AppError> {
    let response =
        agent::run_agent(Arc::clone(&state.config), state.flights.clone(), request).await?;
    Ok(Json(response))
}
