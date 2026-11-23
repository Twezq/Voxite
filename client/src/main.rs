use protocol::{ClientMessage, ServerMessage};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Stdin, stdin},
    net::{
        TcpStream,
        tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
};

#[tokio::main]
async fn main() {
    let stream = TcpStream::connect("127.0.0.1:7878")
        .await
        .expect("Failed to connect to server");
    let (read_half, mut write_half) = stream.into_split();
    let mut keyboard = BufReader::new(stdin());

    println!("Enter your name:");

    let mut name = String::new();

    keyboard.read_line(&mut name).await.unwrap_or(0);
    name = name.trim().to_string();

    let set_name = ClientMessage::SetName { name };

    send(&mut write_half, &set_name).await;

    tokio::spawn(async move {
        receive(read_half).await;
    });

    write(write_half, keyboard).await;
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

async fn write(mut write_half: OwnedWriteHalf, mut keyboard: BufReader<Stdin>) {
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

        let message = ClientMessage::Chat { text: line };

        send(&mut write_half, &message).await;
    }
}

async fn send(writer: &mut OwnedWriteHalf, msg: &ClientMessage) {
    let mut json = serde_json::to_string(msg).expect("Failed to parse JSON");
    json.push('\n');
    let _ = writer.write_all(json.as_bytes()).await;
}
