use protocol::{ClientMessage, ServerMessage};
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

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

    let db = setup_database().await;

    loop {
        let (stream, addr) = listener
            .accept()
            .await
            .expect("Failed to accept connection");

        let clients = Arc::clone(&clients);
        let db = db.clone();

        tokio::spawn(async move { handle_client(stream, clients, addr, db).await });
    }
}

async fn setup_database() -> SqlitePool {
    let options = SqliteConnectOptions::new()
        .filename("voxite.db")
        .create_if_missing(true);

    let db = SqlitePool::connect_with(options)
        .await
        .expect("Failed to open database");

    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS messages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            sender TEXT NOT NULL,
            text TEXT NOT NULL,
            sent_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            )"#,
    )
    .execute(&db)
    .await
    .expect("Failed to create database");

    db
}

async fn handle_client(
    stream: TcpStream,
    clients: Arc<Mutex<HashMap<SocketAddr, OwnedWriteHalf>>>,
    addr: SocketAddr,
    db: SqlitePool,
) {
    // Split stream into read/write half for universal write usage
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);

    let mut line = String::new();

    let bytes_read = reader.read_line(&mut line).await.unwrap_or(0);

    if bytes_read == 0 {
        return;
    }

    let name_error = ServerMessage::Error {
        message: "First message must be setname".to_string(),
    };

    let name = match serde_json::from_str::<ClientMessage>(&line) {
        Ok(ClientMessage::SetName { name }) => name,
        _ => {
            send(&mut write_half, &name_error).await;
            return;
        }
    };

    let name = name.trim().to_string();

    let mut rows: Vec<(String, String)> =
        sqlx::query_as("SELECT sender, text FROM messages ORDER BY id DESC LIMIT 50")
            .fetch_all(&db)
            .await
            .unwrap_or_default();

    rows.reverse();

    for (sender, text) in rows {
        let message = ServerMessage::Chat { from: sender, text };
        send(&mut write_half, &message).await;
    }

    {
        let mut list = clients.lock().await;
        list.insert(addr, write_half);
        broadcast(&mut list, &ServerMessage::UserJoined { name: name.clone() }).await;
    }
    println!("User connected, name: {name}, IP: {addr}");

    loop {
        let mut line = String::new();
        let bytes_read = reader.read_line(&mut line).await.unwrap_or(0);
        {
            let mut list = clients.lock().await;
            if bytes_read == 0 {
                list.remove(&addr);
                broadcast(&mut list, &ServerMessage::UserLeft { name: name.clone() }).await;
                println!("User disconnected, name: {name}, IP: {addr}");
                println!("Users online: {}", list.len());
                break;
            }
        }

        match serde_json::from_str::<ClientMessage>(&line) {
            Ok(ClientMessage::Chat { text }) => {
                let result = sqlx::query(r#"INSERT INTO messages (sender, text) VALUES (?, ?)"#)
                    .bind(&name)
                    .bind(&text)
                    .execute(&db)
                    .await;

                if let Err(e) = result {
                    eprintln!("Failed to save message: {e}")
                }

                let message = ServerMessage::Chat {
                    from: name.clone(),
                    text,
                };
                let mut list = clients.lock().await;
                broadcast(&mut list, &message).await;
            }
            Ok(ClientMessage::SetName { .. }) => {
                let mut list = clients.lock().await;
                let message = ServerMessage::Error {
                    message: "Name already set".to_string(),
                };
                if let Some(writer) = list.get_mut(&addr) {
                    send(writer, &message).await;
                }
            }
            _ => {
                let mut list = clients.lock().await;
                let message = ServerMessage::Error {
                    message: "Error: Invalid message".to_string(),
                };
                if let Some(writer) = list.get_mut(&addr) {
                    send(writer, &message).await;
                }
            }
        }
    }
}

async fn broadcast(list: &mut HashMap<SocketAddr, OwnedWriteHalf>, message: &ServerMessage) {
    for client in list.values_mut() {
        send(client, message).await;
    }
}

async fn send(writer: &mut OwnedWriteHalf, msg: &ServerMessage) {
    let mut json = serde_json::to_string(msg).expect("Failed to parse JSON");
    json.push('\n');
    let _ = writer.write_all(json.as_bytes()).await;
}
