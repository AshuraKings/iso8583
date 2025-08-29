use std::net::SocketAddr;

use uuid::Uuid;

use crate::{configs::db_pool_instance, helpers::socket_addr_to_ipnet};

pub async fn new_log_message(id: &Uuid, msg: &str, reply: &str) -> anyhow::Result<()> {
    let pool = db_pool_instance().await;
    pool.begin().await?;
    sqlx::query(
        "UPDATE socket_accept_log SET msg=$1,reply=$2,updated_at=now(),updated_by=$3 WHERE id=$4",
    )
    .bind(msg)
    .bind(reply)
    .bind("system")
    .bind(id)
    .execute(&pool)
    .await?;
    Ok(())
}

pub async fn new_log_socket(addr: &SocketAddr) -> anyhow::Result<Uuid> {
    let pool = db_pool_instance().await;
    pool.begin().await?;
    let res = Uuid::now_v7();
    sqlx::query("INSERT INTO socket_accept_log(ip,id) VALUES($1,$2)")
        .bind(socket_addr_to_ipnet(addr)?)
        .bind(res)
        .execute(&pool)
        .await?;
    Ok(res)
}
