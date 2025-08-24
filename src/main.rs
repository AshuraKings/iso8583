use iso8583::{configs::AppConfig, load_dotenv};
use redis::Commands;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    load_dotenv()?;
    log::info!("Starting ISO8583 Service...");
    let config = AppConfig::new();
    let redis = config.get_redis_connection().await?;
    let mut conn = redis.get_connection()?;
    match conn.ping::<String>() {
        Ok(s) => log::info!("Redis is reachable! {}", s),
        Err(e) => log::error!("Redis ping failed: {:?}", e),
    }
    Ok(())
}
