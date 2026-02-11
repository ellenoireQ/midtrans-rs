// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use axum::{Router, routing::get};

use crate::{routes, state::AppState};

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(routes::health))
        .route("/greet/:name", get(routes::greet))
        .route("/outbound", get(routes::outbound_call))
        .with_state(state)
}
