use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

fn main() {
    println!("Welcome to Redis Clone CLI");
    let stream = TcpStream::connect("127.0.0.1:6379").expect("Could not connect to Redis server");
    let mut reader = BufReader::new(stream);
    loop {
        let mut input = String::new();

        print!("127.0.0.1:6379> ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim() {
            "EXIT" => {
                println!("GoodBye!");
                break;
            }
            "HELP" => {
                println!(
                    "Available commands:\n  \
                    PING\n  \
                    SET key value\n  \
                    GET key\n  \
                    DELETE key\n  \
                    EXISTS key\n  \
                    HELP\n  \
                    EXIT"
                );
            }
            "" => {}
            _ => {
                reader.get_mut().write_all(input.as_bytes()).unwrap();

                let mut response = String::new();
                reader.read_line(&mut response).unwrap();

                print!("{}", response)
            }
        }
    }
}
