// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use axum::http::StatusCode;

pub async fn health() -> StatusCode {
    StatusCode::NO_CONTENT
}
