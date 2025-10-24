use rdkafka::ClientConfig;
use crate::config::properties::KafkaProperties;
use rdkafka::consumer::{StreamConsumer};
use rdkafka::producer::{FutureProducer};


#[derive(Debug, Clone)]
pub struct KafkaConfig {
    pub properties: KafkaProperties
}

impl KafkaConfig {
    pub fn new(properties: KafkaProperties) -> Self {
        println!("Dados kafka config {:?}", properties);
        Self { properties }
    }

    pub fn payment_stream_consumer(&self) -> StreamConsumer {
        ClientConfig::new()
            .set("bootstrap.servers", &self.properties.brokers)
            .set("group.id", &self.properties.group_id)
            .set("enable.auto.commit", "false")
            .set("auto.offset.reset", "earliest")
            .create()
            .expect("Consumer creation failed")
    }

    pub fn payment_producer(&self) -> FutureProducer {
        ClientConfig::new()
            .set("bootstrap.servers", &self.properties.brokers)
            .create()
            .expect("create producer")
    }
}