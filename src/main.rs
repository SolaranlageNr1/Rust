use axum::{routing::get, Router, response::Json};
use serde_json::{json, Value};


#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(health_check))
        .route("/json", get(json));

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{port}");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("listening on {addr}");
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "OK"
}

async fn json() -> Json<Value> {
    Json(json!({ "data": 42 }))
}