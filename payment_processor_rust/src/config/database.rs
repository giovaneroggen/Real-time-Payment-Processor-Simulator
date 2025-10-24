use sqlx::{Pool, Postgres, postgres::PgPoolOptions};
use crate::config::properties::DatabaseProperties;

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub pool: Pool<Postgres>,
}

impl DatabaseConfig {

    pub async fn connect(properties: &DatabaseProperties) -> Self {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&properties.url)
            .await
            .expect("❌ Falha ao conectar ao banco de dados");

        println!("✅ Banco de dados conectado em {}", &properties.url);
        Self { pool }
    }
}