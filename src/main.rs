use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").expect("Failed to start server");

    let clients = Arc::new(Mutex::new(Vec::new()));

    for result in listener.incoming() {
        let stream = result.expect("Failed to accept connection");
        let stream_for_list = stream.try_clone().expect("Failed to clone stream");

        {
            let mut list = clients.lock().expect("Lock failed");
            list.push(stream_for_list);
        }

        let clients = Arc::clone(&clients);

        thread::spawn(move || {
            handle_client(stream, clients);
        });
    }
}

fn handle_client(mut stream: TcpStream, clients: Arc<Mutex<Vec<TcpStream>>>) {
    println!("User connected.");
    let mut buffer = [0; 1024];
    loop {
        let bytes_read = stream.read(&mut buffer).expect("Failed to read from user");
        if bytes_read == 0 {
            println!("User disconnected.");
            break;
        }
        let mut list = clients.lock().expect("Lock failed");
        for client in list.iter_mut() {
            let _ = client.write_all(&buffer[..bytes_read]);
        }
    }
}
