use protocol::ClientMessage;
use tokio::{
    io::AsyncWriteExt,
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

    pub async fn send_name(&mut self, name: &str) {
        let set_name = ClientMessage::SetName {
            name: name.to_string(),
        };
        self.send_raw(&set_name).await;
    }

    pub async fn send_message(&mut self, text: &str) {
        let message = ClientMessage::Chat {
            text: text.to_string(),
        };
        self.send_raw(&message).await;
    }

    pub async fn connect(address: &str, name: &str) -> (Self, OwnedReadHalf) {
        let stream = TcpStream::connect(address)
            .await
            .expect("Failed to connect to server");

        let (read_half, write_half) = stream.into_split();
        let mut client = Self { writer: write_half };

        client.send_name(name).await;
        (client, read_half)
    }
}
