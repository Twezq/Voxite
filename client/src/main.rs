mod client;

use protocol::ServerMessage;
use tokio::io::{AsyncBufReadExt, BufReader, Stdin, stdin};

use crate::client::{Client, Inbox};

#[tokio::main]
async fn main() {
    let mut keyboard = BufReader::new(stdin());

    println!("Enter your name:");

    let mut name = String::new();

    keyboard.read_line(&mut name).await.unwrap_or(0);
    name = name.trim().to_string();

    let (client, inbox) = Client::connect("127.0.0.1:7878", &name).await;

    tokio::spawn(async move {
        receive(inbox).await;
    });

    write(client, keyboard).await;
}

async fn receive(mut inbox: Inbox) {
    while let Some(message) = inbox.next_message().await {
        match message {
            ServerMessage::Chat { from, text } => {
                println!("{from}: {text}");
            }
            ServerMessage::UserJoined { name } => {
                println!("{name} joined the chat");
            }
            ServerMessage::UserLeft { name } => {
                println!("{name} left the chat");
            }
            ServerMessage::Error { message } => {
                println!("[Error] {message}");
            }
        }
    }

    println!("Disconnected from server");
    std::process::exit(0);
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
