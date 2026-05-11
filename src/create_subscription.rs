use std::{collections::HashMap, sync::Arc};

use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use serde::Deserialize;

use crate::AppState;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSubscriptionPayload {
    payment_method_id: stripe::PaymentMethodId,
    email: String,
}

pub async fn create_subscription(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateSubscriptionPayload>,
) -> impl IntoResponse {
    // procura cliente e paymentMethod
    let (Ok(customer_exists), Ok(payment_method)) = tokio::join!(
        stripe::Customer::list(
            &state.client,
            &stripe::ListCustomers {
                email: Some(&payload.email),
                limit: Some(1),
                ..Default::default()
            },
        ),
        stripe::PaymentMethod::retrieve(&state.client, &payload.payment_method_id, &[])
    ) else {
        return (StatusCode::OK, "");
    };

    // pega se existir, se não cria
    let customer_id = if !customer_exists.data.is_empty() {
        customer_exists.data[0].id.clone()
    } else {
        let customer = stripe::Customer::create(
            &state.client,
            stripe::CreateCustomer {
                email: Some(&payload.email),
                ..Default::default()
            },
        )
        .await
        .unwrap();

        customer.id
    };

    // pega se existir, se não cria
    let attached_payment_id = if payment_method.customer.is_some()
        && payment_method.customer.unwrap().as_object().unwrap().id == customer_id
    {
        payment_method.id
    } else {
        let payment_method = stripe::PaymentMethod::attach(
            &state.client,
            &payload.payment_method_id,
            stripe::AttachPaymentMethod {
                customer: customer_id.clone(),
            },
        )
        .await
        .unwrap();

        payment_method.id
    };

    // cria payload de subscription
    let mut subscription_payload = stripe::CreateSubscription::new(customer_id);

    subscription_payload.default_payment_method = Some(&attached_payment_id);

    let mut metadata = HashMap::new();
    metadata.insert("internal_id".to_string(), "uuid_interno".to_string());
    subscription_payload.metadata = Some(metadata);

    subscription_payload.items = Some(vec![stripe::CreateSubscriptionItems {
        price_data: Some(stripe::SubscriptionPriceData {
            unit_amount: Some(50), // 50 centavos
            currency: stripe::Currency::BRL,
            recurring: stripe::SubscriptionPriceDataRecurring {
                interval: stripe::SubscriptionInterval::Month,
                interval_count: None,
            },
            product: "prod_UNR5j1Hel5dKQA".to_string(),
            ..Default::default()
        }),
        ..Default::default()
    }]);

    // cria subscription
    stripe::Subscription::create(&state.client, subscription_payload)
        .await
        .unwrap();

    (StatusCode::OK, "")
}
