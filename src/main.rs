// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use dotenvy::dotenv;
use midtrans_rs::{environment::environments::Env, state::AppState};
use reqwest::Client;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    let env = Env::GetEnv();

    let client = Client::builder().timeout(Duration::from_secs(10)).build()?;

    let key = std::env::var("MIDTRANS_API").unwrap_or_else(|_| "your-api-key".to_string());

    let state = AppState { client, key, env };
    let order_id = "order-123";
    match state.get_transaction_status(order_id).await {
        Ok(status) => {
            println!("{}", serde_json::to_string_pretty(&status)?);
        }
        Err(e) => {
            eprintln!("Error: {}", e);
        }
    }

    Ok(())
}
