#[cfg(test)]
mod tests {

    use redis::Commands;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use crate::{
        configs::AppConfig,
        helpers::{self, socket_addr_to_ipnet},
        load_dotenv,
    };

    #[tokio::test]
    async fn test_socket_addr_to_ipnet() {
        assert!(load_dotenv().is_ok());
        let config = AppConfig::new();
        let res_client = config.get_tcp_client().await;
        assert!(res_client.is_ok());
        let client = res_client.unwrap();
        let res_addr = client.peer_addr();
        assert!(res_addr.is_ok());
        let addr = res_addr.unwrap();
        let res_ipnet = socket_addr_to_ipnet(&addr);
        assert!(res_ipnet.is_ok());
        let ipnet = res_ipnet.unwrap();
        assert!(ipnet.contains(&addr.ip()));
    }

    #[tokio::test]
    async fn test_tcp_listen() {
        assert!(load_dotenv().is_ok());
        let config = AppConfig::new();
        let res_client = config.get_tcp_client().await;
        assert!(res_client.is_ok());
        let mut client = res_client.unwrap();
        let mut charset = Vec::new();
        charset.extend_from_slice(&helpers::ALPHABETS_LOWER);
        charset.extend_from_slice(&helpers::NUMERICS);
        let req = helpers::random_string(1024, 2048, &charset);
        let res_send = client.write_all(req.as_bytes()).await;
        assert!(res_send.is_ok());
        let mut buffer = Vec::new();
        let res_read = client.read_to_end(&mut buffer).await;
        assert!(res_read.is_ok());
        let received_data = String::from_utf8_lossy(&buffer);
        assert_eq!(received_data, req);
    }

    //#[tokio::test]
    async fn test_tcp_server() {
        assert!(load_dotenv().is_ok());
        let config = AppConfig::new();
        let res_tcp = config.get_tcp_server().await;
        assert!(res_tcp.is_ok());
        let tcp_listener = res_tcp.unwrap();
        assert_eq!(tcp_listener.local_addr().unwrap().port(), 1111);
    }

    #[test]
    fn test_app_port() {
        assert!(load_dotenv().is_ok());
        let config = AppConfig::new();
        assert!(config.app_port.is_some());
        assert_eq!(config.app_port.unwrap(), 1111);
    }

    #[tokio::test]
    async fn test_redis_ping() {
        assert!(load_dotenv().is_ok());
        let config = AppConfig::new();
        let res_redis = config.get_redis_connection().await;
        assert!(res_redis.is_ok());
        let redis = res_redis.unwrap();
        let res_conn = redis.get_connection();
        assert!(res_conn.is_ok());
        let mut conn = res_conn.unwrap();
        let res_ping = conn.ping::<String>();
        assert!(res_ping.is_ok());
        let ping = res_ping.unwrap();
        assert_eq!("PONG".to_owned(), ping);
    }

    #[test]
    fn test_redis_url() {
        assert!(load_dotenv().is_ok());
        let config = AppConfig::new();
        assert!(config.redis_url.is_some());
        assert_eq!(
            config.redis_url.unwrap(),
            "redis://:redis8583pass@localhost:6379/0".to_owned()
        );
    }

    #[test]
    fn init_kafka_producer() {
        assert!(load_dotenv().is_ok());
        let config = AppConfig::new();
        let res_kafka_producer = config.init_kafka_producer();
        assert!(res_kafka_producer.is_ok());
        let kafka_producer = res_kafka_producer.unwrap();
        assert_eq!("iso8583_client", kafka_producer.client().client_id());
    }

    #[test]
    fn test_init_kafka_consumer() {
        assert!(load_dotenv().is_ok());
        let config = AppConfig::new();
        assert!(config.kafka_url.is_some());
    }

    #[tokio::test]
    async fn test_init_db_pool() {
        assert!(load_dotenv().is_ok());
        let config = AppConfig::new();
        let res_pool = config.init_db_pool().await;
        assert!(res_pool.is_ok());
        let pool = res_pool.unwrap();
        let res_row: anyhow::Result<(i64,)> = sqlx::query_as("SELECT $1")
            .bind(150_i64)
            .fetch_one(&pool)
            .await
            .map_err(anyhow::Error::from);
        assert!(res_row.is_ok());
        let row = res_row.unwrap();
        assert_eq!(row, (150_i64,));
        pool.close().await;
    }

    #[test]
    fn test_app_config() {
        assert!(load_dotenv().is_ok());
        let config = AppConfig::new();
        assert!(config.db_pool.is_some());
        assert!(config.database_url.is_some());
        assert_eq!(
            config.database_url.unwrap(),
            "postgres://iso8583:iso8583pass@localhost:5432/iso8583_db".to_owned()
        );
    }
}
