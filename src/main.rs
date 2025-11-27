use std::collections::HashSet;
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
    let mut recognized_commands: HashSet<&str> = HashSet::new();

    recognized_commands.insert("exit");
    recognized_commands.insert("echo");
    recognized_commands.insert("type");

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
        } else if command == "type" {
            let joined_args = args.join(" ");
            let command_arg = joined_args.trim();

            if recognized_commands.contains(command_arg) {
                println!("{} is a shell builtin", command_arg)
            } else {
                println!("{}: command not found", command_arg);
            }
        } else {
            println!("{}: command not found", command);
        }
    }

    io::stdout().flush().unwrap();
}
