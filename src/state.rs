// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use reqwest::Client;

#[derive(Clone)]
pub struct AppState {
    pub client: Client,
    pub key: String,
    pub env: String,
}
