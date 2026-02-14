// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use crate::{error::AppError, state::AppState};
use serde_json::Value;

impl AppState {
    /// Get transaction status from Midtrans API
    ///
    /// # Arguments
    /// * `order_id` - The order ID to check status for
    ///
    /// # Example
    /// ```no_run
    /// use midtrans_rs::state::AppState;
    /// use reqwest::Client;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let state = AppState {
    ///     client: Client::new(),
    ///     key: "your-api-key".to_string(),
    /// };
    ///
    /// let status = state.get_transaction_status("order-123").await?;
    /// println!("{:?}", status);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_transaction_status(&self, order_id: &str) -> Result<Value, AppError> {
        let base_url = if cfg!(feature = "sandbox") {
            "https://api.sandbox.midtrans.com"
        } else {
            "https://api.midtrans.com"
        };

        let url = format!("{}/v2/{}/status", base_url, order_id);
        let response = self
            .client
            .get(&url)
            .basic_auth(&self.key, Some(""))
            .send()
            .await?
            .error_for_status()?;

        Ok(response.json::<Value>().await?)
    }
}
