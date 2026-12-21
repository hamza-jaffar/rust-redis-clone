use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Seek, Write};
use std::io::{
    Error,
    ErrorKind::{InvalidData, NotFound},
};

use crate::database::Database;
use crate::executer::apply_command;
use crate::parser::parse_command;

const FILE_PATH: &str = "data/appendonly.aof";

pub fn append_command(command: &str) -> std::io::Result<()> {
    fs::create_dir_all("data")?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(FILE_PATH)?;

    writeln!(file, "{command}")?;
    file.sync_data()?;

    Ok(())
}

pub fn load_into_database(database: &mut Database) -> std::io::Result<()> {
    match OpenOptions::new()
        .create(true)
        .write(true)
        .read(true)
        .open(FILE_PATH)
    {
        Ok(file) => {
            let mut reader = BufReader::new(file);
            let mut buf = Vec::new();
            let mut index = 0;
            let mut last_valid_position = 0;

            loop {
                buf.clear();
                let bytes_read = reader.read_until(b'\n', &mut buf)?;

                // Reach end of file
                if bytes_read == 0 {
                    break;
                }

                // If line did not end with \n ignore the line
                if !buf.ends_with(b"\n") {
                    reader.get_ref().set_len(last_valid_position)?;
                    reader.get_ref().sync_data()?;
                    break;
                }

                let raw_command = std::str::from_utf8(&buf)
                    .map_err(|e| {
                        Error::new(
                            InvalidData,
                            format!("UTF-8 error at line {}: {}", index + 1, e),
                        )
                    })?
                    .trim_end_matches(&['\r', '\n'][..]);

                match parse_command(raw_command) {
                    Ok(command) => {
                        apply_command(database, command);
                    }
                    Err(error) => {
                        return Err(Error::new(
                            InvalidData,
                            format!("AOF error at line {}: {}", index + 1, error),
                        ));
                    }
                }

                last_valid_position = reader.stream_position()?;

                index += 1;
            }

            Ok(())
        }
        Err(error) => match error.kind() {
            NotFound => Ok(()),
            _ => Err(error),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_command() -> std::io::Result<()> {
        append_command("SET name hamza")?;
        append_command("GET name")?;
        append_command("EXISTS name")?;
        Ok(())
    }
}
