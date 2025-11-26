#[allow(unused_imports)]
use std::io::{self, Write, stdin};

// Parses the user's raw input, returning the command and arguments.
fn parse_input(raw_input: &String) -> (String, Vec<String>) {
    let parts: Vec<&str> = raw_input.split(" ").collect();
    let command = parts[0].trim().to_string();
    let args: Vec<String> = parts[1..].iter().map(|s| s.trim().to_string()).collect();

    (command, args)
}

fn main() {
    loop {
        // Read
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut raw_input = String::new();
        stdin().read_line(&mut raw_input).unwrap();

        let (command, args) = parse_input(&raw_input);

        // Eval & Print
        if command == "exit" {
            break;
        }

        if command == "echo" {
            println!("{}", args.join(" "));
        } else {
            println!("{}: command not found", command);
        }
    }

    io::stdout().flush().unwrap();
}
