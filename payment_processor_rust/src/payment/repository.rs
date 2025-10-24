use crate::config::DatabaseConfig;
use crate::payment::{Payment, PaymentError};
use sqlx::{query_scalar};
use sqlx::query_as;

#[derive(Clone)]
pub struct PaymentRepository {
    db: DatabaseConfig,
}

impl PaymentRepository {

    pub fn new(db: DatabaseConfig) -> Self {
        Self { db }
    }

    pub async fn count_by_event_id(&self, event_id: &str) -> Result<i64, PaymentError> {
        query_scalar!(
            r#"
            SELECT COUNT(id) as "count!: i64" FROM payments
            WHERE event_id = $1
            "#,
            event_id
        )
       .fetch_one(&self.db.pool)
       .await
       .map_err(PaymentError::DatabaseError)
    }

    pub async fn save(&self, payment: &Payment) -> Result<Payment, PaymentError> {
        // IdempotencyViolation
        let count = self.count_by_event_id(&payment.event_id).await?;
        if count > 0 {
            return Err(PaymentError::IdempotencyViolation(payment.event_id.clone()));
        }

        query_as!(
            Payment,
            r#"
            INSERT INTO payments (id, event_id, user_id, amount, method, status, creation_date, last_update_date)
            VALUES ($1, $2, $3, $4, $5, $6, NOW(), NOW())
            RETURNING id, event_id, user_id, amount, method as "method: _", status as "status: _", creation_date, last_update_date
            "#,
            payment.id,
            payment.event_id,
            payment.user_id,
            payment.amount,
            payment.method.to_string(),
            payment.status.to_string()
        )
        .fetch_one(&self.db.pool)
        .await
        .map_err(PaymentError::DatabaseError)
    }


    pub async fn update(&self, payment: &Payment) -> Result<Payment, PaymentError> {
        query_as!(
            Payment,
            r#"
            UPDATE payments
            SET status = $1, last_update_date = NOW()
            WHERE id = $2
            RETURNING id, event_id, user_id, amount, method as "method: _", status as "status: _", creation_date, last_update_date
            "#,
            payment.status.to_string(),
            payment.id
        )
        .fetch_one(&self.db.pool)
        .await
        .map_err(PaymentError::DatabaseError)
    }
}