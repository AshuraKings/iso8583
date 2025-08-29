use iso8583::{
    configs::{app_config_instance, db_pool_instance},
    gracefull_shutdown, load_dotenv, log_on,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    load_dotenv()?;
    log_on();
    log::info!("Starting ISO8583 Service...");
    migrate().await?;
    let config = app_config_instance();
    config.consuming_iso8583().await?;
    gracefull_shutdown().await
}

async fn migrate() -> anyhow::Result<()> {
    let pool = db_pool_instance().await;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(())
}
