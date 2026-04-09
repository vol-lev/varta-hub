use axum::http::StatusCode;
use axum::response::IntoResponse;
use varta_domain::error::DomainError;

use crate::app::error::AppError;
use crate::app::state_keeper::StateError;

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let status = match &self {
            AppError::Domain(DomainError::Validation(_)) => StatusCode::BAD_REQUEST,
            AppError::Domain(DomainError::NotFound { .. }) => StatusCode::NOT_FOUND,
            AppError::Domain(DomainError::Duplicate { .. }) => StatusCode::CONFLICT,
            AppError::Domain(DomainError::Database(_)) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Domain(DomainError::Internal(_)) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::State(StateError::Domain(DomainError::NotFound { .. })) => {
                StatusCode::NOT_FOUND
            }
            AppError::State(StateError::Domain(DomainError::Duplicate { .. })) => {
                StatusCode::CONFLICT
            }
            AppError::State(StateError::Domain(DomainError::Validation(_))) => {
                StatusCode::BAD_REQUEST
            }
            AppError::State(StateError::ChannelClosed) => StatusCode::SERVICE_UNAVAILABLE,
            AppError::State(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Validation(_) => StatusCode::BAD_REQUEST,
            AppError::Config(_) | AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (
            status,
            axum::Json(serde_json::json!({ "error": self.to_string() })),
        )
            .into_response()
    }
}
