use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum ClientMessage {
    SetName { name: String },
    Chat { text: String },
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum ServerMessage {
    Chat { from: String, text: String },
    UserJoined { name: String },
    UserLeft { name: String },
    Error { message: String },
}
