// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use axum::{Json, extract::State};
use serde::Serialize;

use crate::{error::AppError, state::AppState};

pub async fn outbound_call(State(state): State<AppState>) -> Result<Json<Message>, AppError> {
    let response = state
        .client
        .get("https://example.com")
        .send()
        .await?
        .error_for_status()?;

    Ok(Json(Message {
        message: format!("Upstream status: {}", response.status()),
    }))
}

#[derive(Serialize)]
pub struct Message {
    pub message: String,
}
