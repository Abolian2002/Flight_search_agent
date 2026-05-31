use axum::{Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    #[error("OpenAI API key is missing. Set OPENAI_API_KEY or enable DEMO_MODE=true.")]
    MissingOpenAiKey,
    #[error(transparent)]
    Flight(#[from] crate::flight_api::FlightSearchError),
    #[error("agent failed: {0}")]
    Agent(String),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::MissingOpenAiKey => StatusCode::PRECONDITION_REQUIRED,
            AppError::Flight(crate::flight_api::FlightSearchError::MissingRapidApiKey) => {
                StatusCode::PRECONDITION_REQUIRED
            }
            AppError::Flight(crate::flight_api::FlightSearchError::UpstreamStatus(_)) => {
                StatusCode::BAD_GATEWAY
            }
            AppError::Flight(_) | AppError::Agent(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        (
            status,
            Json(ErrorBody {
                error: self.to_string(),
            }),
        )
            .into_response()
    }
}
