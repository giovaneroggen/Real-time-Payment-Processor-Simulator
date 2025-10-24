use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use sqlx::Type;
use strum_macros::{EnumString, Display};
use crate::payment::PaymentEvent;

#[derive(Debug, Clone)]
pub struct Payment {
    pub id: Uuid,
    pub event_id: String, // chave de idempotência
    pub user_id: String,
    pub amount: f64,
    pub status: PaymentStatus,
    pub method: PaymentMethod,
    pub creation_date: Option<DateTime<Utc>>,
    pub last_update_date: Option<DateTime<Utc>>
}

impl Payment {
    pub fn from_event(event: PaymentEvent) -> Self {
        Self {
            id: Uuid::new_v4(),
            event_id: event.event_id,
            user_id: event.user_id,
            amount: event.amount,
            method: event.method,
            status: PaymentStatus::Processing,
            creation_date: None,
            last_update_date: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, EnumString, Display, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[sqlx(type_name = "TEXT")]
pub enum PaymentMethod {
    Pix,
    CreditCard,
    DebitCard,
    Boleto,
    Transfer,
}

#[derive(Debug, Clone, Serialize, Deserialize, EnumString, Display, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[sqlx(type_name = "TEXT")]
pub enum PaymentStatus {
    Processing,
    Approved,
    Declined,
    Failed,
    FailedValidation,
}
