// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;
use tracing::error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("validation error: {0}")]
    Validation(String),
    #[error("network error")]
    Network(#[from] reqwest::Error),
    #[error("resource not found")]
    NotFound,
    #[error("internal error")]
    Internal,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::Validation(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::Network(err) => {
                error!(error = %err, "network error");
                (StatusCode::BAD_GATEWAY, "upstream request failed".into())
            }
            AppError::NotFound => (StatusCode::NOT_FOUND, "not found".into()),
            AppError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "internal error".into()),
        };

        let body = Json(ErrorResponse { message });
        (status, body).into_response()
    }
}

#[derive(Serialize)]
struct ErrorResponse {
    message: String,
}
