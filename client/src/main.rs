use connection::{Client, Inbox};
use protocol::ServerMessage;
use tokio::io::{AsyncBufReadExt, BufReader, Stdin, stdin};

#[tokio::main]
async fn main() {
    let mut keyboard = BufReader::new(stdin());

    let (mut client, mut inbox) = match Client::connect("127.0.0.1:7878").await {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("Couldn't connect to the server: {e}");
            return;
        }
    };

    loop {
        let choice = ask(&mut keyboard, "1) Log in   2) Register").await;
        if choice != "1" && choice != "2" {
            println!("Pick 1 or 2");
            continue;
        }

        let username = ask(&mut keyboard, "Username: ").await;
        let password = ask(&mut keyboard, "Password: ").await;

        match choice.as_str() {
            "1" => client.login(&username, &password).await,
            "2" => client.register(&username, &password).await,
            _ => {
                println!("Pick 1 or 2");
                continue;
            }
        }
        match inbox.next_message().await {
            Some(ServerMessage::LoggedIn { username }) => {
                println!("Welcome, {username}");
                break;
            }
            Some(ServerMessage::Error { message }) => {
                eprintln!("Error: {message}");
            }
            Some(_) => {}
            None => {
                println!("Server closed the connection");
                return;
            }
        }
    }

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
            ServerMessage::LoggedIn { .. } => {}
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

async fn ask(keyboard: &mut BufReader<Stdin>, question: &str) -> String {
    println!("{question}");
    let mut answer = String::new();
    keyboard.read_line(&mut answer).await.unwrap_or(0);
    answer.trim().to_string()
}
