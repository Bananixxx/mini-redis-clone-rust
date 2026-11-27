pub mod database;
pub mod entry;
pub mod protocol;
pub mod server;

use crate::database::Database;
use crate::server::start_server;
use std::sync::{Arc, Mutex};

fn main() {
    let db = Arc::new(Mutex::new(Database::new()));
    println!("Redis-clone started");
    start_server(db);
}