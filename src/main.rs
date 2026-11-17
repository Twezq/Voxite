use std::{
    collections::HashMap,
    io::{Read, Write},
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
    println!("User connected: {addr}");
    let mut buffer = [0; 1024];
    loop {
        let bytes_read = stream.read(&mut buffer).unwrap_or(0);
        let mut list = clients.lock().expect("Lock failed");
        if bytes_read == 0 {
            list.remove(&addr);
            println!("User disconnected: {addr}");
            println!("Users online: {}", list.len()); // How do you put it inside the println?
            break;
        }

        for client in list.values_mut() {
            let _ = client.write_all(&buffer[..bytes_read]);
        }
    }
}
