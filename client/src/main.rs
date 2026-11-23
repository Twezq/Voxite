mod client;

use protocol::ServerMessage;
use tokio::{
    io::{AsyncBufReadExt, BufReader, Stdin, stdin},
    net::tcp::OwnedReadHalf,
};

use crate::client::Client;

#[tokio::main]
async fn main() {
    let mut keyboard = BufReader::new(stdin());

    println!("Enter your name:");

    let mut name = String::new();

    keyboard.read_line(&mut name).await.unwrap_or(0);
    name = name.trim().to_string();

    let (client, read_half) = Client::connect("127.0.0.1:7878", &name).await;

    tokio::spawn(async move {
        receive(read_half).await;
    });

    write(client, keyboard).await;
}

async fn receive(read_half: OwnedReadHalf) {
    let mut reader = BufReader::new(read_half);

    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line).await.unwrap_or(0);
        if read == 0 {
            println!("Disconnected from server");
            std::process::exit(0);
        }

        match serde_json::from_str::<ServerMessage>(&line) {
            Ok(ServerMessage::Chat { from, text }) => {
                println!("{from}: {text}");
            }
            Ok(ServerMessage::UserJoined { name }) => {
                println!("{name} joined the chat");
            }
            Ok(ServerMessage::UserLeft { name }) => {
                println!("{name} left the chat");
            }
            Ok(ServerMessage::Error { message }) => {
                println!("[Error] {message}");
            }
            _ => {
                println!("[Error] Received invalid message");
            }
        }
    }
}

async fn write(mut client: Client, mut keyboard: BufReader<Stdin>) {
    loop {
        let mut line = String::new();

        let read = keyboard.read_line(&mut line).await.unwrap_or(0);
        if read == 0 {
            return;
        }
        line = line.trim().to_string();
        if line.is_empty() {
            continue;
        }

        client.send_message(&line).await;
    }
}
