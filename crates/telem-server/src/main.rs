use std::{collections::HashMap, path::{Path, PathBuf}};

use anyhow::Result;
use axum::{Router, routing::get, serve};

#[tokio::main]
async fn main() -> Result<()> {
    let app = Router::new().route("/checkhealth", get(|| async { "good!" }));

    let listener = tokio::net::TcpListener::bind("localhost:7676").await?;
    serve(listener, app).await?;
    Ok(())
}
