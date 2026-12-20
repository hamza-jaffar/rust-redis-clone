use crate::command::Command;

pub fn parse_command(input: &str) -> Result<Command, String> {
    let mut parts = input.split_whitespace();

    let command = parts.next().map(|cmd| cmd.to_uppercase());
    let first_argument = parts.next();
    let second_argument = parts.next();

    match command.as_deref() {
        Some("PING") => {
            if first_argument.is_some() || second_argument.is_some() || parts.next().is_some() {
                return Err(String::from("PING doesn't accept arguments"));
            }
            Ok(Command::Ping)
        }

        Some("GET") => match first_argument {
            Some(key) => {
                if second_argument.is_some() || parts.next().is_some() {
                    return Err(String::from("GET doesn't accept extra arguments"));
                }
                Ok(Command::Get(key.to_string()))
            }
            None => Err(String::from("Get command requires a key")),
        },

        Some("SET") => match first_argument {
            Some(key) => match second_argument {
                Some(value) => {
                    if parts.next().is_some() {
                        return Err(String::from("SET doesn't accept extra arguments"));
                    }
                    Ok(Command::Set(key.to_string(), value.to_string()))
                }
                None => Err(String::from("Set command requires a value")),
            },
            None => Err(String::from("Set command requires a key")),
        },

        Some("DELETE") => match first_argument {
            Some(key) => {
                if second_argument.is_some() || parts.next().is_some() {
                    return Err(String::from("DELETE doesn't accept extra arguments"));
                }
                Ok(Command::Delete(key.to_string()))
            }
            None => Err(String::from("DELETE command requires a key")),
        },

        Some("EXISTS") => match first_argument {
            Some(key) => {
                if second_argument.is_some() || parts.next().is_some() {
                    return Err(String::from("EXISTS doesn't accept extra arguments"));
                }
                Ok(Command::Exists(key.to_string()))
            }
            None => Err(String::from("EXISTS command requires a key")),
        },

        _ => Err(String::from("Invalid argument")),
    }
}
