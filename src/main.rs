mod protocol;

use std::{collections::HashMap, net::SocketAddr, sync::Arc};

use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream, tcp::OwnedWriteHalf},
    sync::Mutex,
};

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878")
        .await
        .expect("Failed to start server");

    // Universal list location of all clients for every task to use.
    let clients = Arc::new(Mutex::new(HashMap::new()));

    loop {
        let (stream, addr) = listener
            .accept()
            .await
            .expect("Failed to accept connection");

        let clients = Arc::clone(&clients);

        tokio::spawn(async move { handle_client(stream, clients, addr).await });
    }
}

async fn handle_client(
    mut stream: TcpStream,
    clients: Arc<Mutex<HashMap<SocketAddr, OwnedWriteHalf>>>,
    addr: SocketAddr,
) {
    // Asks for users name and connect them after they answered
    let _ = stream.write_all(b"Enter your name: ").await;
    let (read_half, write_half) = stream.into_split();

    // Split stream into read/write half for universal write usage
    let mut reader = BufReader::new(read_half);
    let mut name = String::new();

    let bytes_read = reader.read_line(&mut name).await.unwrap_or(0);

    if bytes_read == 0 {
        return;
    }

    let name = name.trim().to_string();
    {
        let mut list = clients.lock().await;
        list.insert(addr, write_half);
        broadcast(&mut list, &format!("{name} joined the chat\n")).await;
    }
    println!("User connected, name: {name}, IP: {addr}");

    loop {
        let mut line = String::new();
        let bytes_read = reader.read_line(&mut line).await.unwrap_or(0);
        let mut list = clients.lock().await;
        if bytes_read == 0 {
            list.remove(&addr);
            broadcast(&mut list, &format!("{name} left the chat\n")).await;
            println!("User disconnected, name: {name}, IP: {addr}");
            println!("Users online: {}", list.len());
            break;
        }

        let message = format!("{name}: {line}");

        broadcast(&mut list, &message).await;
    }
}

async fn broadcast(list: &mut HashMap<SocketAddr, OwnedWriteHalf>, message: &str) {
    for client in list.values_mut() {
        let _ = client.write_all(message.as_bytes()).await;
    }
}
