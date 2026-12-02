#[derive(PartialEq)]
pub enum Screen {
    Login,
    Chat,
}

pub enum Command {
    Login { username: String, password: String },
    Register { username: String, password: String },
    Chat { text: String },
}
