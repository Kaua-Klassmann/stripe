use std::{fs, sync::Arc};

use axum::{
    Router,
    response::Html,
    routing::{delete, get, patch, post},
};
use tokio::net::TcpListener;

mod cancel_subscription;
mod create_payment;
mod create_subscription;
mod upgrade_subscription;
mod webhook;

struct AppState {
    client: stripe::Client,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let client = stripe::Client::new(std::env::var("STRIPE_SECRET").unwrap());

    let state = Arc::new(AppState { client });

    let app = Router::new()
        .route("/", get(index))
        .route(
            "/subscriptions",
            post(create_subscription::create_subscription),
        )
        .route(
            "/subscriptions/{id}",
            patch(upgrade_subscription::upgrade_subscription),
        )
        .route(
            "/subscriptions/{id}",
            delete(cancel_subscription::cancel_subscription),
        )
        .route("/payments", post(create_payment::create_payment))
        .route("/webhook", post(webhook::webhook))
        .with_state(state);

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Server running on port 3000");

    axum::serve(listener, app).await.unwrap();
}

async fn index() -> Html<String> {
    Html(fs::read_to_string("public/index.html").unwrap())
}
