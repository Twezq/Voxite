use protocol::{ClientMessage, ServerMessage};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{
        TcpStream,
        tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
};

pub struct Client {
    writer: OwnedWriteHalf,
}

impl Client {
    async fn send_raw(&mut self, msg: &ClientMessage) {
        let mut json = serde_json::to_string(msg).expect("Failed to parse JSON");
        json.push('\n');
        let _ = self.writer.write_all(json.as_bytes()).await;
    }

    pub async fn send_message(&mut self, text: &str) {
        let message = ClientMessage::Chat {
            text: text.to_string(),
        };
        self.send_raw(&message).await;
    }

    pub async fn connect(address: &str) -> (Self, Inbox) {
        let stream = TcpStream::connect(address)
            .await
            .expect("Failed to connect to server");

        let (read_half, write_half) = stream.into_split();
        (
            Self { writer: write_half },
            Inbox {
                reader: BufReader::new(read_half),
            },
        )
    }

    pub async fn register(&mut self, username: &str, password: &str) {
        let msg = ClientMessage::Register {
            username: username.to_string(),
            password: password.to_string(),
        };
        self.send_raw(&msg).await;
    }

    pub async fn login(&mut self, username: &str, password: &str) {
        let msg = ClientMessage::Login {
            username: username.to_string(),
            password: password.to_string(),
        };
        self.send_raw(&msg).await;
    }
}

pub struct Inbox {
    reader: BufReader<OwnedReadHalf>,
}

impl Inbox {
    pub async fn next_message(&mut self) -> Option<ServerMessage> {
        loop {
            let mut line = String::new();
            let read_line = self.reader.read_line(&mut line).await.unwrap_or(0);

            if read_line == 0 {
                return None;
            }

            if let Ok(message) = serde_json::from_str::<ServerMessage>(&line) {
                return Some(message);
            }
        }
    }
}
