use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum ClientMessage {
    Register { username: String, password: String },
    Login { username: String, password: String },
    Chat { text: String },
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum ServerMessage {
    LoggedIn { username: String },
    Chat { from: String, text: String },
    UserJoined { name: String },
    UserLeft { name: String },
    Error { message: String },
}
