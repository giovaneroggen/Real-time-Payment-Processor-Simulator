use thiserror::Error;

#[derive(Error, Debug)]
pub enum PaymentError {
    #[error("Pagamento com event_id `{0}` já processado")]
    IdempotencyViolation(String),

    #[error("Erro no banco de dados: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Kafka error: {0}")]
    Kafka(#[from] rdkafka::error::KafkaError),

    #[error("Serde error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("Erro inesperado: {0}")]
    Unexpected(String),
}

impl From<anyhow::Error> for PaymentError {
    fn from(err: anyhow::Error) -> Self {
        PaymentError::Unexpected(err.to_string())
    }
}
