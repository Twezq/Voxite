use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use protocol::{ClientMessage, ServerMessage};
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

use std::{collections::HashMap, net::SocketAddr, sync::Arc};

use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream, tcp::OwnedWriteHalf},
    sync::Mutex,
};

const DEFAULT_CHANNEL: i64 = 1;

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
        r#"CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            password_hash TEXT NOT NULL
        )"#,
    )
    .execute(&db)
    .await
    .expect("Failed to create users database");

    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS servers (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            owner_id INTEGER REFERENCES users(id)
            )"#,
    )
    .execute(&db)
    .await
    .expect("Failed to create servers database");

    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS channels (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            server_id INTEGER NOT NULL REFERENCES servers(id),
            name TEXT NOT NULL
            )"#,
    )
    .execute(&db)
    .await
    .expect("Failed to create channels database");

    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS server_members (
            user_id INTEGER NOT NULL REFERENCES users(id),
            server_id INTEGER NOT NULL REFERENCES servers(id),
            PRIMARY KEY (user_id, server_id)
            )"#,
    )
    .execute(&db)
    .await
    .expect("Failed to create server_members database");

    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS messages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            channel_id INTEGER NOT NULL REFERENCES channels(id),
            sender TEXT NOT NULL,
            text TEXT NOT NULL,
            sent_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            )"#,
    )
    .execute(&db)
    .await
    .expect("Failed to create messages database");

    sqlx::query(
        r#"
        INSERT OR IGNORE INTO servers (id, name) VALUES (1, 'Voxite')
        "#,
    )
    .execute(&db)
    .await
    .expect("Failed to insert setup value servers-1_Voxite");

    sqlx::query(
        r#"
        INSERT OR IGNORE INTO channels (id, server_id, name) VALUES (1, 1, 'general')
        "#,
    )
    .execute(&db)
    .await
    .expect("Failed to insert setup value channels-1_1_general");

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

    let name = loop {
        let mut line = String::new();

        let bytes_read = reader.read_line(&mut line).await.unwrap_or(0);

        if bytes_read == 0 {
            return;
        }

        match serde_json::from_str::<ClientMessage>(&line) {
            Ok(ClientMessage::Register { username, password }) => {
                let username = username.trim().to_string();
                match register_user(&db, &username, &password).await {
                    Ok(()) => {
                        break username;
                    }
                    Err(message) => {
                        let err = ServerMessage::Error { message };
                        send(&mut write_half, &err).await;
                    }
                }
            }
            Ok(ClientMessage::Login { username, password }) => {
                let username = username.trim().to_string();
                if check_login(&db, &username, &password).await {
                    break username;
                }
                let err = ServerMessage::Error {
                    message: "Wrong username or password".to_string(),
                };
                send(&mut write_half, &err).await;
            }
            Ok(ClientMessage::Chat { .. }) => {
                let err = ServerMessage::Error {
                    message: "Log in first".to_string(),
                };
                send(&mut write_half, &err).await;
            }
            Err(_) => {
                let err = ServerMessage::Error {
                    message: "Invalid message".to_string(),
                };
                send(&mut write_half, &err).await;
            }
        }
    };

    let msg = &ServerMessage::LoggedIn {
        username: name.clone(),
    };
    send(&mut write_half, msg).await;

    let mut rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT sender, text FROM messages WHERE channel_id = ? ORDER BY id DESC LIMIT 50",
    )
    .bind(DEFAULT_CHANNEL)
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
                let result = sqlx::query(
                    r#" INSERT INTO messages (channel_id, sender, text) VALUES (?, ?, ?)"#,
                )
                .bind(DEFAULT_CHANNEL)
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
            Ok(ClientMessage::Register { .. } | ClientMessage::Login { .. }) => {
                let mut list = clients.lock().await;
                let message = ServerMessage::Error {
                    message: "Already logged in".to_string(),
                };
                if let Some(writer) = list.get_mut(&addr) {
                    send(writer, &message).await;
                }
            }
            _ => {
                let mut list = clients.lock().await;
                let message = ServerMessage::Error {
                    message: "Invalid message".to_string(),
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

fn hash_password(password: &str) -> String {
    Argon2::default()
        .hash_password(password.as_bytes())
        .expect("Hashing failed")
        .to_string()
}

fn verify_password(password: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => {
            eprintln!("Stored password hash is invalid");
            false
        }
    }
}

async fn register_user(db: &SqlitePool, username: &str, password: &str) -> Result<(), String> {
    if username.is_empty() {
        return Err("Username must not be empty".to_string());
    }
    if username.len() > 32 {
        return Err("Username length must be 32 or below".to_string());
    } else if password.len() < 8 {
        return Err("Password length must be 8 or above".to_string());
    }

    let password = password.to_string();

    let hash = tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .expect("Failed to hash password");

    let result = sqlx::query(r#"INSERT INTO users (username, password_hash) VALUES (?, ?)"#)
        .bind(username)
        .bind(hash)
        .execute(db)
        .await;

    match result {
        Ok(_) => Ok(()),
        Err(e)
            if e.as_database_error()
                .is_some_and(|d| d.is_unique_violation()) =>
        {
            Err("Username already taken".to_string())
        }
        Err(e) => {
            eprintln!("Failed to add username: {e}");
            Err("Could not create account".to_string())
        }
    }
}

async fn check_login(db: &SqlitePool, username: &str, password: &str) -> bool {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT password_hash FROM users WHERE username = ?")
            .bind(username)
            .fetch_optional(db)
            .await
            .unwrap_or(None);

    match row {
        Some((hash,)) => {
            let password = password.to_owned();
            tokio::task::spawn_blocking(move || verify_password(&password, &hash))
                .await
                .unwrap_or(false)
        }
        None => false,
    }
}
