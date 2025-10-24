use serde::{Serialize, Deserialize};
pub(crate) use crate::payment::model::PaymentMethod;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentEvent {
    pub event_id: String, // UUID gerado pelo produtor
    pub user_id: String,
    pub amount: f64,
    pub method: PaymentMethod,
}