// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use axum::{Json, extract::Path};
use serde::Serialize;

use crate::error::AppError;

pub async fn greet(Path(name): Path<String>) -> Result<Json<Message>, AppError> {
    if name.trim().is_empty() {
        return Err(AppError::Validation("name cannot be empty".into()));
    }

    Ok(Json(Message {
        message: format!("Hello, {name}!"),
    }))
}

#[derive(Serialize)]
pub struct Message {
    pub message: String,
}
