use std::sync::{Arc, LazyLock, Mutex};

use clap::Parser;
use sqlx::postgres::PgPoolOptions;
use tokio::net::{TcpListener, TcpStream};

use crate::services::handle_connection;

static APP_CONFIG: LazyLock<Arc<Mutex<Option<AppConfig>>>> =
    LazyLock::new(|| Arc::new(Mutex::new(None)));

pub fn app_config_instance() -> AppConfig {
    let mut opt_config = APP_CONFIG.lock().unwrap();
    if let None = *opt_config {
        *opt_config = Some(AppConfig::new());
    }
    opt_config.clone().unwrap_or(AppConfig::new())
}

static DB_POOL: LazyLock<Arc<Mutex<Option<sqlx::Pool<sqlx::Postgres>>>>> =
    LazyLock::new(|| Arc::new(Mutex::new(None)));

pub async fn db_pool_instance() -> sqlx::Pool<sqlx::Postgres> {
    let config = app_config_instance();
    let mut opt_pool = DB_POOL.lock().unwrap();
    if let None = *opt_pool {
        *opt_pool = Some(config.init_db_pool().await.unwrap());
    }
    opt_pool.clone().unwrap()
}

pub fn reset_db_pool() {
    let mut opt_pool = DB_POOL.lock().unwrap();
    *opt_pool = None;
}

#[derive(Clone, Debug, Parser)]
pub struct AppConfig {
    #[arg(long, env)]
    pub db_pool: Option<u32>,
    #[arg(long, env)]
    pub database_url: Option<String>,
    #[arg(long, env)]
    pub kafka_url: Option<String>,
    #[arg(long, env)]
    pub redis_url: Option<String>,
    #[arg(long, env)]
    pub app_port: Option<u16>,
}

impl AppConfig {
    pub fn new() -> Self {
        AppConfig::parse()
    }

    pub async fn get_tcp_server(&self) -> anyhow::Result<TcpListener> {
        let addr = self
            .app_port
            .clone()
            .map(|p| format!("0.0.0.0:{}", p))
            .unwrap_or("0.0.0.0:1111".to_string());
        TcpListener::bind(addr.as_str())
            .await
            .map_err(anyhow::Error::from)
    }

    pub async fn get_tcp_client(&self) -> anyhow::Result<TcpStream> {
        let addr = self
            .app_port
            .clone()
            .map(|p| format!("0.0.0.0:{}", p))
            .unwrap_or("0.0.0.0:1111".to_string());
        TcpStream::connect(addr.as_str())
            .await
            .map_err(anyhow::Error::from)
    }

    pub async fn consuming_iso8583(&self) -> anyhow::Result<()> {
        let tcp_listener = self.get_tcp_server().await?;
        loop {
            match tcp_listener.accept().await {
                Ok((socket, addr)) => {
                    handle_connection(socket, addr).await;
                }
                Err(e) => {
                    log::error!("Error accepting TCP connection: {:?}", e);
                    break;
                }
            }
        }
        Ok(())
    }

    pub async fn get_redis_connection(&self) -> anyhow::Result<redis::Client> {
        let redis_url = self
            .redis_url
            .clone()
            .unwrap_or("redis://:aku:redis8583pass@localhost:6379/0".to_owned());
        redis::Client::open(redis_url).map_err(anyhow::Error::from)
    }

    pub fn init_kafka_producer(&self) -> anyhow::Result<kafka::producer::Producer> {
        let kafka_url = self
            .kafka_url
            .clone()
            .unwrap_or("localhost:9092".to_owned());
        kafka::producer::Producer::from_hosts(vec![kafka_url])
            .with_required_acks(kafka::client::RequiredAcks::All)
            .with_client_id("iso8583_client".to_owned())
            .create()
            .map_err(anyhow::Error::from)
    }

    pub async fn init_db_pool(&self) -> anyhow::Result<sqlx::Pool<sqlx::Postgres>> {
        PgPoolOptions::new()
            .max_connections(self.db_pool.unwrap_or(1))
            .connect(
                &self.database_url.clone().unwrap_or(
                    "postgres://iso8583:iso8583pass@localhost:5432/iso8583_db".to_owned(),
                ),
            )
            .await
            .map_err(anyhow::Error::from)
    }
}
