#[allow(unused_imports)]
use std::io::{self, Write, stdin};

fn main() {
    loop {
        // Read
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut raw_command = String::new();
        stdin().read_line(&mut raw_command).unwrap();
        let command = raw_command.trim();

        if command == "exit" {
            break;
        }

        // Eval & Print
        println!("{}: command not found", command);
    }

    io::stdout().flush().unwrap();
}
