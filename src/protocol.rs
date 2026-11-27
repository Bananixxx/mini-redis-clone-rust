use std::io::Write;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use crate::Database;

pub fn handle_command(stream: &mut TcpStream, db: &Arc<Mutex<Database>>, arguments: Vec<&str>) {
    if arguments.is_empty() {
        let _ = stream.write_all(b"Error: No command provided\n");
        return;
    }

    let command = arguments[0].to_uppercase();
    let command_args = &arguments[1..];

    match command.as_str() {
        "GET" => {
            let Some(key) = command_args.first() else {
                let _ = stream.write_all(b"Error: GET requires a key\n");
                return;
            };

            let response = {
                let guard = db.lock().unwrap();
                match guard.get(key) {
                    Some(entry) => format!("OK:\n {} \n {}", entry.get_value(), entry.get_ttl()),
                    None => "Not found\n".to_string(),
                }
            };

            let _ = stream.write_all(response.as_bytes());
        }
        "SET" => {
            let Some(key) = command_args.first() else {
                let _ = stream.write_all(b"Error: SET requires a key\n");
                return;
            };
            let Some(value) = command_args.get(1) else {
                let _ = stream.write_all(b"Error: SET requires a value\n");
                return;
            };

            let ttl: u32 = match command_args.get(2) {
                Some(raw_ttl) => match raw_ttl.parse::<u32>() {
                    Ok(parsed) => parsed,
                    Err(_) => {
                        let _ = stream.write_all(b"Error: TTL must be a non-negative integer\n");
                        return;
                    }
                },
                None => 0,
            };

            {
                let mut guard = db.lock().unwrap();
                guard.set(
                    (*key).to_string(),
                    "string".to_string(),
                    (*value).to_string(),
                    ttl,
                );
            }

            let _ = stream.write_all(b"OK\n");
        }
        "DELETE" => {
            let Some(key) = command_args.first() else {
                let _ = stream.write_all(b"Error: DELETE requires a key\n");
                return;
            };

            let response = {
                let mut guard = db.lock().unwrap();
                match guard.delete(key) {
                    Some(entry) => format!("OK\n"),
                    None => "Not found\n".to_string(),
                }
            };

            let _ = stream.write_all(response.as_bytes());
        }
        _ => {
            let response = format!("Error: Unknown command '{}'\n", command);
            let _ = stream.write_all(response.as_bytes());
        }
    }
}