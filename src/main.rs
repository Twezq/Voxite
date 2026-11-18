use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").expect("Failed to start server");

    // Universal list location of all clients for every thread to use.
    let clients = Arc::new(Mutex::new(HashMap::new()));

    for result in listener.incoming() {
        let stream = result.expect("Failed to accept connection");
        let addr = stream.peer_addr().expect("Failed to grab IP");

        let clients = Arc::clone(&clients);

        thread::spawn(move || {
            handle_client(stream, clients, addr);
        });
    }
}

fn handle_client(
    mut stream: TcpStream,
    clients: Arc<Mutex<HashMap<SocketAddr, TcpStream>>>,
    addr: SocketAddr,
) {
    // Asks for users name and connect them after they answered
    let _ = stream.write_all(b"Enter your name: ");
    let stream_for_list = stream.try_clone().expect("Failed to clone stream");

    // Move stream into reader
    let mut reader = BufReader::new(stream);
    let mut name = String::new();

    let bytes_read = reader.read_line(&mut name).unwrap_or(0);

    if bytes_read == 0 {
        return;
    }

    let name = name.trim().to_string();
    {
        let mut list = clients.lock().expect("Lock failed");
        list.insert(addr, stream_for_list);
        broadcast(&mut list, &format!("{name} joined the chat\n"));
    }
    println!("User connected, name: {name}, IP: {addr}");

    loop {
        let mut line = String::new();
        let bytes_read = reader.read_line(&mut line).unwrap_or(0);
        let mut list = clients.lock().expect("Lock failed");
        if bytes_read == 0 {
            list.remove(&addr);
            broadcast(&mut list, &format!("{name} left the chat\n"));
            println!("User disconnected, name: {name}, IP: {addr}");
            println!("Users online: {}", list.len());
            break;
        }

        let message = format!("{name}: {line}");

        broadcast(&mut list, &message);
    }
}

fn broadcast(list: &mut HashMap<SocketAddr, TcpStream>, message: &str) {
    for client in list.values_mut() {
        let _ = client.write_all(message.as_bytes());
    }
}
