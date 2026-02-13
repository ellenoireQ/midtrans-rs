// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use axum::{Router, routing::get};

use crate::{routes, state::AppState};

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(routes::health))
        .route("/greet/:name", get(routes::greet))
        .route("/outbound", get(routes::get_transaction_status))
        .with_state(state)
}
