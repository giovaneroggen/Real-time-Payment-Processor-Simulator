use std::env;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct KafkaProperties {
    pub brokers: String,
    pub topic: String,
    pub group_id: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseProperties {
    pub url: String,
}

#[derive(Clone, Debug)]
pub struct Properties {
    pub kafka: KafkaProperties,
    pub database: DatabaseProperties,
}

impl Properties {
    pub fn from_env() -> Self {
        let brokers = env::var("KAFKA_BROKERS").unwrap_or_else(|_| "localhost:9092".to_string());
        let topic = env::var("KAFKA_TOPIC").unwrap_or_else(|_| "payments".to_string());
        let group_id = env::var("KAFKA_GROUP_ID").unwrap_or_else(|_| "payment-consumer-group".to_string());
        let db_url = env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://localhost:5432/payments_db".to_string());

        Properties {
            kafka: KafkaProperties {
                brokers,
                topic,
                group_id,
            },
            database: DatabaseProperties { url: db_url },
        }
    }
}
