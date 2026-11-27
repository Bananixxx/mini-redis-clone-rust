use std::net::{TcpListener, TcpStream};
use std::io::Read;
use std::sync::{Arc, Mutex};
use crate::protocol;
use crate::Database;

pub fn handle_client(mut stream: TcpStream, db: &Arc<Mutex<Database>>) {
    let mut buffer = [0; 512];
    stream.read(&mut buffer).expect("Failed to read from client!");
    let request = String::from_utf8_lossy(&buffer[..]);
    println!("Received request: {}", request);
    protocol::handle_command(&mut stream, db, request.split_whitespace().collect());
}

pub fn start_server(db: Arc<Mutex<Database>>) {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("New connection: {}", stream.peer_addr().unwrap());
                handle_client(stream, &db);
            }
            Err(e) => {
                println!("Connection failed: {}", e);
            }
        }
    }
}