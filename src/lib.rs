pub mod configs;
pub mod helpers;
pub mod tests;

pub fn load_dotenv() -> anyhow::Result<()> {
    dotenv::dotenv()?;
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
    Ok(())
}
