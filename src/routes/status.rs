// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{error::AppError, state::AppState};

#[derive(Serialize, Deserialize)]
pub struct TransactionRequest {
    order_id: String,
}

pub async fn get_transaction_status(
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let response = state
        .client
        .get("https://api.sandbox.midtrans.com/v2/order-123/status")
        .basic_auth(&state.key, Some(""))
        .send()
        .await?
        .error_for_status()?;

    Ok(Json(response.json::<Value>().await?))
}

#[derive(Serialize)]
pub struct Message {
    pub message: String,
}
