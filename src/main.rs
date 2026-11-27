pub mod database;
pub mod entry;
pub mod server;
pub mod protocol;

use std::sync::{Arc, Mutex};
use crate::database::Database;
use crate::server::start_server;


fn main() {
    let database = database::Database::new();

    start_server();
}


