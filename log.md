### 1. Rust — Module System & Structs | 25.11.2026

- **Learned:** Module organization, visibility (`pub`), ownership, borrowing and mutable references in Rust.
- **Practiced:** Creating and linking `entry` and `database` modules, defining structs and implementing CRUD operations using `HashMap` and `Option`.
- **Challenges:** Working with references (`&`, `&mut`), understanding ownership when passing `String` values and handling optional entries.
- **Next:** Continue developing the Redis-like key-value store.

### 2. Rust — TCP & Communication | 26.11.2026

- **Learned:** TCP communication fundamentals, `TcpStream`, reading and writing data, buffering and handling connection termination.
- **Practiced:** Implementing a basic TCP echo handler using `Read`, `Write`, `TcpStream` and a fixed-size 512-byte buffer.
- **Challenges:** Understanding stream-based communication, handling partial reads, managing mutable access to the stream and handling I/O errors.
- **Next:** Communication protocol.

### 3. Rust — Command Handling & Synchronization | 27.11.2026

- **Learned:** Command dispatching, pattern matching, shared state management using `Arc<Mutex<T>>`, and synchronized access to shared resources.
- **Practiced:** Implementing a command handler, parsing command arguments, validating input, accessing the database through a shared mutex, and sending responses over TCP.
- **Challenges:** Understanding shared ownership, thread-safe database access, mutex locking, borrowing command arguments, and managing lock scope.
- **Next:** Continue expanding the command handling.