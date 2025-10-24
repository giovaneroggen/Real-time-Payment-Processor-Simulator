use payment_processor_simulator::payment::model::{Payment, PaymentMethod, PaymentStatus};
use payment_processor_simulator::payment::event::PaymentEvent;
use serde_json;
use std::str::FromStr;

#[test]
fn should_create_payment_from_event() {
    let event = PaymentEvent {
        event_id: "evt-123".into(),
        user_id: "usr-001".into(),
        amount: 99.9,
        method: PaymentMethod::Pix,
    };

    let payment = Payment::from_event(event.clone());

    assert_eq!(payment.event_id, event.event_id);
    assert_eq!(payment.user_id, event.user_id);
    assert_eq!(payment.amount, 99.9);
    assert_eq!(payment.method, PaymentMethod::Pix);
    assert_eq!(payment.status, PaymentStatus::Processing);
}

#[test]
fn should_serialize_and_deserialize_payment_method() {
    let pix = PaymentMethod::Pix;
    let json = serde_json::to_string(&pix).unwrap();
    assert_eq!(json, "\"pix\"");

    let decoded: PaymentMethod = serde_json::from_str("\"credit_card\"").unwrap();
    assert_eq!(decoded, PaymentMethod::CreditCard);

    // também testa o Display e o FromStr do strum
    assert_eq!(pix.to_string(), "pix");
    assert_eq!(PaymentMethod::from_str("boleto").unwrap(), PaymentMethod::Boleto);
}

#[test]
fn should_serialize_and_deserialize_payment_status() {
    let approved = PaymentStatus::Approved;
    let json = serde_json::to_string(&approved).unwrap();
    assert_eq!(json, "\"approved\"");

    let decoded: PaymentStatus = serde_json::from_str("\"failed_validation\"").unwrap();
    assert_eq!(decoded, PaymentStatus::FailedValidation);

    assert_eq!(approved.to_string(), "approved");
    assert_eq!(PaymentStatus::from_str("processing").unwrap(), PaymentStatus::Processing);
}
