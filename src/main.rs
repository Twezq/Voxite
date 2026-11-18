use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").expect("Failed to start server");

    let clients = Arc::new(Mutex::new(HashMap::new()));

    for result in listener.incoming() {
        let stream = result.expect("Failed to accept connection");
        let addr = stream.peer_addr().expect("Failed to grab IP");
        let stream_for_list = stream.try_clone().expect("Failed to clone stream");

        // 1. Move this maybe?
        {
            let mut list = clients.lock().expect("Lock failed");
            list.insert(addr, stream_for_list);
        }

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
    let _ = stream.write_all(b"Enter your name: ");
    let mut reader = BufReader::new(stream);
    let mut name = String::new();

    let bytes_read = reader.read_line(&mut name).unwrap_or(0);

    // 3. Maybe move this thing into a function?
    if bytes_read == 0 {
        let mut list = clients.lock().expect("Lock failed");
        list.remove(&addr);
        return;
    }

    let name = name.trim().to_string();
    println!("User connected, name: {name}, IP: {addr}");
    // 2. add "client connected" text to other clients here!
    loop {
        let mut line = String::new();
        let bytes_read = reader.read_line(&mut line).unwrap_or(0);
        let mut list = clients.lock().expect("Lock failed");
        if bytes_read == 0 {
            list.remove(&addr);
            println!("User disconnected, name: {name}, IP: {addr}");
            println!("Users online: {}", list.len());
            break;
        }

        let message = format!("{name}: {line}");

        for client in list.values_mut() {
            let _ = client.write_all(message.as_bytes());
        }
    }
}
