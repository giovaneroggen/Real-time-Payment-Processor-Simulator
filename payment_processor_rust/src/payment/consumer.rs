use std::sync::Arc;
use rdkafka::consumer::{CommitMode, Consumer, StreamConsumer};
use rdkafka::message::BorrowedMessage;
use rdkafka::Message;
use serde_json::from_slice;
use tokio_stream::StreamExt;

use crate::config::kafka::KafkaConfig;
use crate::payment::{
    error::PaymentError,
    event::PaymentEvent,
    model::{Payment},
    repository::PaymentRepository,
};

#[derive(Clone)]
pub struct PaymentConsumer {
    consumer: Arc<StreamConsumer>,
    repository: Arc<PaymentRepository>,
    kafka_config: Arc<KafkaConfig>,
}

impl PaymentConsumer {
    /// Cria uma nova instância do consumer, recebendo dependências externas.
    pub fn new(repository: Arc<PaymentRepository>, kafka_config: Arc<KafkaConfig>) -> Self {
        let consumer = Arc::new(kafka_config.payment_stream_consumer());
        Self { consumer, repository , kafka_config}
    }

    pub fn subscribe(&self) {
        self.consumer
            .subscribe(&[&self.kafka_config.properties.topic])
            .expect("Falha ao se inscrever no tópico Kafka");
        println!("📡 Inscrito no tópico '{}'", self.kafka_config.properties.topic);
    }

    /// Inicia o loop principal de consumo.
    pub async fn run(&self) {
        println!("🟢 PaymentConsumer iniciado — aguardando mensagens...");
        let mut stream = self.consumer.stream();
        while let Some(message_result) = stream.next().await {
            match message_result {
                Ok(msg) => {
                    match self.process_message(&msg).await {
                        Ok(payment) => {
                            println!("✅ Pagamento persistido: {:?}", payment);
                            if let Err(e) = self.consumer.commit_message(&msg, CommitMode::Async) {
                                eprintln!("⚠️ Falha ao commitar offset: {:?}", e);
                            }
                        }
                        Err(err) => eprintln!("❌ Erro ao processar mensagem: {:?}", err),
                    }
                }
                Err(e) => eprintln!("⚠️ Erro no Kafka consumer: {:?}", e),
            }
        }
    }

    /// Processa uma mensagem individual
    async fn process_message(&self, msg: &BorrowedMessage<'_>) -> Result<Payment, PaymentError> {
        let payload = msg.payload().ok_or(PaymentError::Unexpected("Mensagem sem payload".to_string()))?;

        // 1️⃣ Desserializa o evento recebido
        let event: PaymentEvent = from_slice(payload).map_err(PaymentError::SerializationError)?;
        println!("📥 Recebido evento de pagamento: {:?}", event);

        // 2️⃣ Cria entidade de pagamento
        let payment = Payment::from_event(event);

        self.repository.save(&payment).await
    }
}
