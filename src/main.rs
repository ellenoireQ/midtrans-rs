// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Fitrian Musya

use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_env_filter("info").init();

    let addr: SocketAddr = "127.0.0.1:3000".parse().expect("invalid address");
    if let Err(err) = midtrans_rs::run(addr).await {
        eprintln!("server error: {err}");
    }
}
