use std::fs::{self, OpenOptions};
use std::io::Write;

pub fn append_command(command: &str) -> std::io::Result<()> {
    fs::create_dir_all("data")?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("data/appendonly.aof")?;

    writeln!(file, "{command}")?;
    file.sync_data()?;

    Ok(())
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
