use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};

use crate::AppState;

pub async fn upgrade_subscription(
    State(state): State<Arc<AppState>>,
    Path(id): Path<stripe::SubscriptionId>,
) -> impl IntoResponse {
    let subscription = stripe::Subscription::retrieve(&state.client, &id, &[])
        .await
        .unwrap();

    stripe::Subscription::update(
        &state.client,
        &id,
        stripe::UpdateSubscription {
            proration_behavior: Some(
                stripe::generated::billing::subscription::SubscriptionProrationBehavior::AlwaysInvoice
            ),
            payment_behavior: Some(stripe::SubscriptionPaymentBehavior::ErrorIfIncomplete),
            items: Some(vec![stripe::UpdateSubscriptionItems {
                id: Some(subscription.items.data.first().unwrap().id.to_string()),
                price_data: Some(stripe::SubscriptionPriceData {
                    unit_amount: Some(100), // 1 real
                    currency: stripe::Currency::BRL,
                    recurring: stripe::SubscriptionPriceDataRecurring {
                        interval: stripe::SubscriptionInterval::Month,
                        interval_count: None,
                    },
                    product: "prod_UNR5j1Hel5dKQA".to_string(),
                    ..Default::default()
                }),
                ..Default::default()
            }]),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    (StatusCode::OK, "")
}
