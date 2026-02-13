// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

pub mod app;
pub mod error;
pub mod routes;
pub mod state;

use dotenvy::dotenv;
use reqwest::Client;
use std::net::SocketAddr;
use std::time::Duration;
use tracing::info;

pub async fn run(addr: SocketAddr) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let client = Client::builder().timeout(Duration::from_secs(5)).build()?;
    dotenv().ok();
    let key = std::env::var("MIDTRANS_API").unwrap_or_default();

    let app_state = state::AppState { client, key };
    let app = app::build_router(app_state);

    info!(%addr, "server listening");

    axum::serve(tokio::net::TcpListener::bind(addr).await?, app).await?;

    Ok(())
}
