// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use serde_json::Value;
use crate::{error::AppError, state::AppState};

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
        let url = format!("https://api.sandbox.midtrans.com/v2/{}/status", order_id);
        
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
