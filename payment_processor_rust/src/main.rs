mod config;
mod payment;

use std::sync::Arc;
use tokio;
use tokio::signal;
use tokio::time::{sleep, Duration};
use crate::config::{DatabaseConfig, KafkaConfig, Properties};
use crate::payment::{PaymentConsumer, PaymentRepository};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("🚀 Iniciando Payment Processor Simulator...");
    let properties = Properties::from_env();
    println!("🔧 Configurações carregadas: {:?}", properties);
    let database_config = DatabaseConfig::connect(&properties.database).await;
    println!("✅ Banco de dados conectado");

    let kafka_config = Arc::new(KafkaConfig::new(properties.kafka));
    println!("✅ Kafka configurado");

    let payment_repo = Arc::new(PaymentRepository::new(database_config));

    let consumer = PaymentConsumer::new(payment_repo.clone(), kafka_config.clone());

    consumer.subscribe();

    let consumer_handle = tokio::spawn(async move {
        consumer.run().await;
    });

    signal::ctrl_c().await?;
    println!("🛑 Recebido sinal de parada. Encerrando...");

    // 8️⃣ Dá um tempo para o consumer finalizar
    sleep(Duration::from_secs(1)).await;

    consumer_handle.abort();

    Ok(())
}
