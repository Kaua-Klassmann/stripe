use std::{collections::HashMap, sync::Arc};

use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use serde::Deserialize;
use serde_json::json;

use crate::AppState;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePaymentPayload {
    email: String,
    payment_type: PaymentType,
    payment_method_id: Option<stripe::PaymentMethodId>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PaymentType {
    Card,
    Pix,
}

pub async fn create_payment(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreatePaymentPayload>,
) -> impl IntoResponse {
    // procura cliente
    let customer_exists = stripe::Customer::list(
        &state.client,
        &stripe::ListCustomers {
            email: Some(&payload.email),
            limit: Some(1),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    // pega id se existir, se não cria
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

    match payload.payment_type {
        PaymentType::Pix => {
            let mut payment_intent_payload =
                stripe::CreatePaymentIntent::new(50, stripe::Currency::BRL);

            let mut metadata = HashMap::new();
            metadata.insert("internal_id".to_string(), "uuid_interno".to_string());

            payment_intent_payload.customer = Some(customer_id);
            payment_intent_payload.payment_method_types = Some(vec!["pix".to_string()]);
            payment_intent_payload.payment_method_options =
                Some(stripe::CreatePaymentIntentPaymentMethodOptions {
                    pix: Some(stripe::CreatePaymentIntentPaymentMethodOptionsPix {
                        // expira em 1 dia (maximo é 14 dias e minimo é 10 segundos)
                        expires_after_seconds: Some(86400),
                        ..Default::default()
                    }),
                    ..Default::default()
                });
            payment_intent_payload.metadata = Some(metadata);

            let payment_intent =
                stripe::PaymentIntent::create(&state.client, payment_intent_payload)
                    .await
                    .unwrap();

            let pix = payment_intent
                .next_action
                .unwrap()
                .pix_display_qr_code
                .unwrap();

            (
                StatusCode::OK,
                Json(json!({
                    "code": pix.data,
                    "qrCode": pix.image_url_svg
                })),
            )
        }
        PaymentType::Card => {
            let mut payment_method = stripe::PaymentMethod::retrieve(
                &state.client,
                &payload.payment_method_id.clone().unwrap(),
                &[],
            )
            .await
            .unwrap();

            if payment_method.customer.is_none()
                || payment_method.customer.unwrap().as_object().unwrap().id != customer_id
            {
                payment_method = stripe::PaymentMethod::attach(
                    &state.client,
                    &payload.payment_method_id.unwrap(),
                    stripe::AttachPaymentMethod {
                        customer: customer_id.clone(),
                    },
                )
                .await
                .unwrap()
            }

            let mut metadata = HashMap::new();
            metadata.insert("internal_id".to_string(), "uuid_interno".to_string());

            let mut payment_intent_payload =
                stripe::CreatePaymentIntent::new(50, stripe::Currency::BRL);

            payment_intent_payload.customer = Some(customer_id);
            payment_intent_payload.payment_method_types = Some(vec!["card".to_string()]);
            payment_intent_payload.payment_method = Some(payment_method.id);
            payment_intent_payload.metadata = Some(metadata);

            let payment_intent =
                stripe::PaymentIntent::create(&state.client, payment_intent_payload)
                    .await
                    .unwrap();

            let payment_intent_confirmation = stripe::PaymentIntent::confirm(
                &state.client,
                &payment_intent.id,
                stripe::PaymentIntentConfirmParams::default(),
            )
            .await
            .unwrap();

            (
                StatusCode::OK,
                Json(json!({
                    "status": payment_intent_confirmation.status
                })),
            )
        }
    }
}
