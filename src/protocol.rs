use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::io::Write;
use crate::Database;


pub fn handle_command(stream: &mut TcpStream, db: &Arc<Mutex<Database>>, arguments: Vec<&str>) {
    if arguments.is_empty() {
        let response = "Error: No command provided".as_bytes();
        stream.write(response).expect("Failed to write response!");
        return;
    }
    let command = arguments[0].to_uppercase();
    let command_args = Vec::from_iter(arguments[1..].iter().cloned());

        match command.as_str() {
            "GET" => {
                let Some(key) = command_args.first() else {
                    let _ = stream.write_all(b"Error: GET requires a key\n");
                    return;
                };
                let guard = db.lock().unwrap();
                match guard.get(key) {
                    Some(entry) => {
                        let response = format!("OK: {:?}\n", entry);
                        let _ = stream.write_all(response.as_bytes());
                    }
                    None => {
                        let _ = stream.write_all(b"Not found\n");
                    }
                }
            }
            "SET" => {
                let Some(key) = command_args.first() else {
                    let _ = stream.write_all(b"Error: SET requires a key\n");
                    return;
                }
                //type value ttl
            }
        }
    
}