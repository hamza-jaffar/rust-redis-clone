use std::sync::RwLock;

use crate::{
    command::{Command, Response},
    database::Database,
    persistence::append_command,
};

pub fn execute(database: &RwLock<Database>, command: Command) -> Response {
    match command {
        Command::Set(key, value) => {
            let cmd = format!("SET {key} {value}");
            match append_command(&cmd) {
                Ok(()) => {
                    database.write().unwrap().set(key, value);
                    Response::SimpleString(String::from("OK"))
                }
                Err(error) => Response::Error(error.to_string()),
            }
        }
        Command::Get(key) => match database.read().unwrap().get(&key) {
            Some(value) => Response::BulkString(value.clone()),
            None => Response::Nil,
        },
        Command::Delete(key) => {
            let mut db = database.write().unwrap();
            let cmd = format!("DELETE {key}");

            match append_command(&cmd) {
                Ok(()) => match db.delete(&key) {
                    Some(_) => Response::Integer(1),
                    None => Response::Integer(0),
                },
                Err(error) => Response::Error(error.to_string()),
            }
        }
        Command::Exists(key) => {
            if database.read().unwrap().exists(&key) {
                Response::Integer(1)
            } else {
                Response::Integer(0)
            }
        }
        Command::Ping => Response::SimpleString(String::from("PONG")),
    }
}

pub fn apply_command(database: &mut Database, command: Command) -> Response {
    match command {
        Command::Set(key, value) => {
            database.set(key, value);
            Response::SimpleString(String::from("OK"))
        }
        Command::Get(key) => match database.get(&key) {
            Some(value) => Response::SimpleString(value.clone()),
            None => Response::Nil,
        },
        Command::Delete(key) => match database.delete(&key) {
            Some(_) => Response::Integer(1),
            None => Response::Integer(0),
        },
        _ => Response::Nil,
    }
}
