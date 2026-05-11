use axum::{
    body::Bytes,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use stripe_webhook::{EventObject, Webhook};

pub async fn webhook(header: HeaderMap, body: Bytes) -> impl IntoResponse {
    let event = Webhook::construct_event(
        str::from_utf8(&body).unwrap(),
        header.get("stripe-signature").unwrap().to_str().unwrap(),
        &std::env::var("STRIPE_WEBHOOK_SECRET").unwrap(),
    )
    .unwrap();

    match event.data.object {
        EventObject::PaymentIntentSucceeded(payment_intent) => {
            // continua se veio de pagamento unico, ignora se veio de subscription pois já é tratado em InvoicePaymentSucceeded
            let Some(internal_id) = payment_intent.metadata.get("internal_id") else {
                return (StatusCode::OK, "");
            };

            println!("Pagamento aprovado: {}", payment_intent.id);
            println!("Id interno: {}", internal_id);
        }
        EventObject::InvoicePaymentSucceeded(invoice) => {
            println!("Pagamento de assinatura aprovada: {}", invoice.id.unwrap());
            println!(
                "Id interno da subscription: {}",
                invoice
                    .parent
                    .unwrap()
                    .subscription_details
                    .unwrap()
                    .metadata
                    .unwrap()
                    .get("internal_id")
                    .unwrap()
            );
        }
        EventObject::CustomerSubscriptionDeleted(subscription) => {
            println!("Assinatura cancelada: {}", subscription.id);
            println!(
                "Id interno: {}",
                subscription.metadata.get("internal_id").unwrap()
            );
        }
        _ => {}
    }

    (StatusCode::OK, "")
}
