use std::net::SocketAddr;

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

use crate::repos::logs;

pub async fn handle_connection(mut socket: TcpStream, addr: SocketAddr) {
    let mut buffer = vec![0; 1024];
    let mut message = "".to_owned();
    loop {
        let n = match socket.read(&mut buffer).await {
            Ok(0) => return,
            Ok(n) => n,
            Err(e) => {
                log::error!("Failed to read from socket: {:?}", e);
                if let Err(e) = socket.write_all("We have any error".as_bytes()).await {
                    log::error!("Failed to send from socket: {:?}", e);
                }
                return;
            }
        };
        log::info!("Received {} bytes from {}", n, addr);
        let received_data = String::from_utf8_lossy(&buffer[..n]);
        message.push_str(&received_data);
        if n < 1024 {
            break;
        }
    }
    if message.is_empty() {
        return;
    }
    log::info!("Accepted connection from: {}", addr);
    let id = match logs::new_log_socket(&addr).await {
        Ok(i) => i,
        Err(e) => {
            log::error!("Failed to log socket: {:?}", e);
            if let Err(e) = socket.write_all("We have any error".as_bytes()).await {
                log::error!("Failed to send from socket: {:?}", e);
            }
            return;
        }
    };
    log::info!("Logged connection with ID: {:?}", id);
    let reply = message.clone();
    if let Err(e) = logs::new_log_message(&id, &message, &reply).await {
        log::error!("Failed to log message: {:?}", e);
        if let Err(e) = socket.write_all("We have any error".as_bytes()).await {
            log::error!("Failed to send from socket: {:?}", e);
        }
        return;
    }
    if let Err(e) = socket.write_all(reply.as_bytes()).await {
        log::error!("Failed to send from socket: {:?}", e);
    }
}
