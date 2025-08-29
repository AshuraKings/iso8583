use crate::configs::{db_pool_instance, reset_db_pool};

pub mod configs;
pub mod helpers;
pub mod repos;
pub mod services;
pub mod tests;

pub fn load_dotenv() -> anyhow::Result<()> {
    dotenv::dotenv()?;
    Ok(())
}

pub fn log_on() {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
}

pub async fn gracefull_shutdown() -> anyhow::Result<()> {
    use tokio::signal::unix::{SignalKind, signal};
    let mut sigterm = signal(SignalKind::terminate())?;
    let mut sigint = signal(SignalKind::interrupt())?;
    tokio::select! {
        _ = sigterm.recv() => {
            end_all().await?;
            log::info!("Received SIGTERM, shutting down gracefully...");
        }
        _ = sigint.recv() => {
            end_all().await?;
            log::info!("Received SIGINT, shutting down gracefully...");
        }
    }
    Ok(())
}

async fn end_all() -> anyhow::Result<()> {
    let pool = db_pool_instance().await;
    pool.close().await;
    reset_db_pool();
    Ok(())
}
