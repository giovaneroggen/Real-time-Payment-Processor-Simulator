use payment_processor_rust::config::properties::{Properties, KafkaProperties, DatabaseProperties};
use std::env;

#[test]
fn should_load_properties_from_env() {
    // limpa e define variáveis de ambiente
    env::set_var("KAFKA_BROKERS", "broker1:9092,broker2:9092");
    env::set_var("KAFKA_TOPIC", "test-topic");
    env::set_var("KAFKA_GROUP_ID", "test-group");
    env::set_var("DATABASE_URL", "postgres://user:pass@localhost:5432/test_db");

    let props = Properties::from_env();

    assert_eq!(props.kafka.brokers, "broker1:9092,broker2:9092");
    assert_eq!(props.kafka.topic, "test-topic");
    assert_eq!(props.kafka.group_id, "test-group");
    assert_eq!(props.database.url, "postgres://user:pass@localhost:5432/test_db");
}

#[test]
fn should_load_default_values_when_env_missing() {
    // garante que as variáveis não estão setadas
    env::remove_var("KAFKA_BROKERS");
    env::remove_var("KAFKA_TOPIC");
    env::remove_var("KAFKA_GROUP_ID");
    env::remove_var("DATABASE_URL");

    let props = Properties::from_env();

    assert_eq!(props.kafka.brokers, "localhost:9092");
    assert_eq!(props.kafka.topic, "payments");
    assert_eq!(props.kafka.group_id, "payment-consumer-group");
    assert_eq!(props.database.url, "postgres://localhost:5432/payments_db");
}
