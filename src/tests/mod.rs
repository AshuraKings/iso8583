pub mod configs;
pub mod helpers;

#[cfg(test)]
mod tests {
    use crate::load_dotenv;

    #[test]
    fn test_load_dotenv() {
        let result = load_dotenv();
        assert!(result.is_ok());
        let db_url = std::env::var("DATABASE_URL");
        log::info!("DATABASE_URL: {:?}", db_url);
        assert!(db_url.is_ok());
    }
}
