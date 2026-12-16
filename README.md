# Voxite

Voxite is a chat app I built as my first Rust project, inspired by Discord. It’s finished at v0.1: accounts and live chat work, and the bigger ideas are written down for the future.

Please note that the current state of the project is not ready for public use.

## Screenshots
![The login screen](screenshots/login.png)

![The chat screen](screenshots/chat.png)

## Features
- Desktop GUI (egui) with a login screen and a chat screen
- Account login and creation
- Message history saved in a SQLite database
- Terminal client
- Password hashing
- Many users chatting live at the same time
- Clear messages when the server is down or the connection drops

## Running the project
**Requirements**: 
- Rust ([https://rustup.rs](https://rustup.rs)).
- The first build takes a few minutes; after that it’s fast.

**Steps**:
1. Download the project:
```bash
git clone https://github.com/Twezq/Voxite.git
cd Voxite
```
2. Start the server:
```bash
cargo run -p server
```
3. In another terminal, start a client:
```bash
cargo run -p gui
# or
cargo run -p client
```

**Notes**:
- The server listens on `127.0.0.1:7878`, so only on your own computer.
- `voxite.db` gets created in the folder you run the server from.

## Architecture
| Crate | What it does |
|--|--|
| `server` | Processes, validates, stores, and executes everything. |
| `protocol` | Defines every message the client and server can send, shared by both. |
| `connection` | The network crate used by both the client and the server. All receiving and sending goes through here. |
| `client` | A terminal client: log in and chat from the command line. Used for testing purposes. |
| `gui` | The desktop app (egui), with a login screen and a chat screen. |

```mermaid
flowchart LR
  gui --> connection
  client --> connection
  connection -- "JSON over TCP" --> server
  server --> db[(SQLite)]
  protocol --> connection
  protocol --> server
```

## Design decisions
- Passwords are never stored raw, instead they are hashed with argon2. Hashing runs in `spawn_blocking` so other users' chat keeps flowing while someone logs in.
- The server never trusts the client. All login, validation and message checks all happen server-side.
- Errors for wrong username or wrong password are the same. This prevents username / password checking, so nobody can find out which usernames exist.
- All protocol requests are in JSON. This makes it easier for debugging and testing purposes. A different idea suggests using compact binary for more efficient internet usage.
- The project is a Cargo workspace. The server and clients share one protocol crate, so when a message changes, the compiler points at every place that needs updating.
- The lock on the user list is released before saving to the database.

## Known limitations
- No encryption. All messages travel in plain JSON, which makes it **not safe for public use**.
- Currently there is one shared chatroom for everyone. There are no servers, channels, private messaging, etc. The tables for the servers and channels do exist, but they aren't implemented yet.
- The GUI needs to be restarted if disconnected from the server.
- No rate limiting.

## Future ideas
The possibilities for this project are limitless. I suggest taking a look at [IDEAS](IDEAS.md), as it explains my stance and scope of the project. My view is more directed for the users, not focusing on the profit from Voxite.

## License
MIT. See [LICENSE](LICENSE).
