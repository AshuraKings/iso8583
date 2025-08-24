use std::net::SocketAddr;

use clap::Parser;
use sqlx::postgres::PgPoolOptions;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

#[derive(Debug, Parser)]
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

async fn handle_connection(mut socket: TcpStream, addr: SocketAddr) {
    log::info!("Accepted connection from: {}", addr);
    let mut buffer = vec![0; 1024];
    let mut message = "".to_owned();
    loop {
        let n = match socket.read(&mut buffer).await {
            Ok(0) => break, // Connection closed
            Ok(n) => n,
            Err(e) => {
                log::error!("Failed to read from socket: {:?}", e);
                if let Err(e) = socket.write_all("We have any error".as_bytes()).await {
                    log::error!("Failed to send from socket: {:?}", e);
                }
                return;
            }
        };
        let received_data = String::from_utf8_lossy(&buffer[..n]);
        message.push_str(&received_data);
    }
    if let Err(e) = socket.write_all(message.as_bytes()).await {
        log::error!("Failed to send from socket: {:?}", e);
    }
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
        tokio::spawn(async move {
            loop {
                match tcp_listener.accept().await {
                    Ok((socket, addr)) => {
                        tokio::spawn(async move {
                            handle_connection(socket, addr).await;
                        });
                    }
                    Err(e) => {
                        log::error!("Error accepting TCP connection: {:?}", e);
                        return;
                    }
                }
            }
        });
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
