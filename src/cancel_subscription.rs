use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};

use crate::AppState;

pub async fn cancel_subscription(
    State(state): State<Arc<AppState>>,
    Path(id): Path<stripe::SubscriptionId>,
) -> impl IntoResponse {
    stripe::Subscription::update(
        &state.client,
        &id,
        stripe::UpdateSubscription {
            cancel_at_period_end: Some(true),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    (StatusCode::OK, "")
}
