use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{
    Arc, RwLock,
    atomic::{AtomicBool, Ordering},
};
use std::thread;
use std::time::Duration;

use crate::command::Response;
use crate::database::Database;
use crate::executer::execute;
use crate::parser::parse_command;
use crate::persistence::load_into_database;
use crate::protocol::response_to_string;

mod command;
mod database;
mod executer;
mod parser;
mod persistence;
mod protocol;

const MAX_CONNECTIONS: usize = 2;

fn main() -> std::io::Result<()> {
    // Shared database
    let database = Arc::new(RwLock::new(Database::new()));

    // Recover database before accepting connections
    {
        let mut db = database.write().unwrap();
        load_into_database(&mut db)?;
    }

    // Shared shutdown signal
    let shutdown = Arc::new(AtomicBool::new(false));

    let shutdown_signal = Arc::clone(&shutdown);

    // Handle Ctrl+C
    ctrlc::set_handler(move || {
        println!("\nShutdown signal received.");
        shutdown_signal.store(true, Ordering::SeqCst);
    })
    .expect("Error setting Ctrl+C handler");

    let listener = TcpListener::bind("127.0.0.1:6379")?;

    // Non-blocking listener allows us to check shutdown periodically
    listener.set_nonblocking(true)?;

    println!("Redis Clone listening on 127.0.0.1:6379");

    let mut handles = Vec::new();

    while !shutdown.load(Ordering::SeqCst) {
        cleanup_finished_threads(&mut handles);

        match listener.accept() {
            Ok((stream, _address)) => {
                if handles.len() >= MAX_CONNECTIONS {
                    println!("Maximum connections reached.");

                    drop(stream);
                    continue;
                }
                let db = Arc::clone(&database);
                let shutdown_flag = Arc::clone(&shutdown);

                let handle = thread::spawn(move || {
                    if let Err(error) = handle_connection(stream, db, shutdown_flag) {
                        println!("CONNECTION ERROR: {error}");
                    }
                });

                handles.push(handle);
            }

            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(100));
            }

            Err(error) => {
                println!("CONNECTION FAILED: {error}");
            }
        }
    }

    println!("Stopping server...");

    // Wait for all connection threads
    for handle in handles {
        if handle.join().is_err() {
            println!("A connection thread panicked.");
        }
    }

    println!("Server stopped successfully.");

    Ok(())
}

fn handle_connection(
    stream: TcpStream,
    database: Arc<RwLock<Database>>,
    shutdown: Arc<AtomicBool>,
) -> std::io::Result<()> {
    // Wake up periodically to check the shutdown flag
    stream.set_read_timeout(Some(Duration::from_millis(200)))?;

    let mut reader = BufReader::new(stream);

    loop {
        if shutdown.load(Ordering::SeqCst) {
            break;
        }

        let mut message = String::new();

        let size = match reader.read_line(&mut message) {
            Ok(size) => size,

            Err(error)
                if error.kind() == ErrorKind::WouldBlock || error.kind() == ErrorKind::TimedOut =>
            {
                continue;
            }

            Err(error) if error.kind() == ErrorKind::Interrupted => {
                continue;
            }

            Err(error) => return Err(error),
        };

        if size == 0 {
            break;
        }

        println!("MESSAGE: {message}");

        let response_raw = match parse_command(&message) {
            Ok(command) => execute(&database, command),
            Err(error) => Response::Error(error),
        };

        let response = response_to_string(&response_raw);

        reader.get_mut().write_all(response.as_bytes())?;
        reader.get_mut().write_all(b"\r\n")?;
    }

    Ok(())
}

fn cleanup_finished_threads(handles: &mut Vec<thread::JoinHandle<()>>) {
    let mut index = 0;

    while index < handles.len() {
        if handles[index].is_finished() {
            let handle = handles.swap_remove(index);

            if handle.join().is_err() {
                println!("A connection thread panicked.");
            }
        } else {
            index += 1;
        }
    }
}
