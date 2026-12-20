use crate::{
    command::{Command, Response},
    database::Database,
};

pub fn execute(database: &mut Database, command: Command) -> Response {
    match command {
        Command::Set(key, value) => {
            database.set(key, value);
            Response::SimpleString(String::from("OK"))
        }
        Command::Get(key) => match database.get(&key) {
            Some(value) => Response::BulkString(value.clone()),
            None => Response::Nil,
        },
        Command::Delete(key) => match database.delete(&key) {
            Some(_) => Response::Integer(1),
            None => Response::Integer(0),
        },
        Command::Exists(key) => {
            if database.exists(&key) {
                Response::Integer(1)
            } else {
                Response::Integer(0)
            }
        }
        Command::Ping => Response::SimpleString(String::from("PONG")),
    }
}
