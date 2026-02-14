// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use thiserror::Error;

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
