use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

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

fn main() -> std::io::Result<()> {
    let database = Arc::new(Mutex::new(Database::new()));

    {
        let mut db = database.lock().unwrap();
        load_into_database(&mut db)?;
    }

    let lisnter = TcpListener::bind("127.0.0.1:6379").expect("Failed to bind server");

    println!("Redis Clone lisntenig on 127.0.0.1:6379");

    for stream in lisnter.incoming() {
        match stream {
            Ok(stream) => {
                let db = Arc::clone(&database);

                thread::spawn(move || {
                    if let Err(error) = handle_connection(stream, db) {
                        println!("CONNECTION ERROR: {error}")
                    }
                });
            }

            Err(error) => {
                println!("CONNECTION FAILED: {error}")
            }
        }
    }

    Ok(())
}

fn handle_connection(stream: TcpStream, database: Arc<Mutex<Database>>) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);

    loop {
        let mut message = String::new();

        let size = reader.read_line(&mut message)?;

        if size == 0 {
            break;
        }

        println!("MESSAGE: {message}");
        let command = parse_command(&message);

        match command {
            Ok(value) => {
                let response_raw = {
                    let mut db = database.lock().unwrap();
                    execute(&mut db, value)
                };

                let response = response_to_string(&response_raw);
                reader.get_mut().write_all(response.as_bytes())?;
                reader.get_mut().write_all(b"\r\n")?;
            }
            Err(error) => {
                let response_raw = Response::Error(error);
                let response = response_to_string(&response_raw);
                reader.get_mut().write_all(response.as_bytes())?;
                reader.get_mut().write_all(b"\r\n")?;
            }
        }
    }

    Ok(())
}
