#[allow(unused_imports)]
use std::io::{self, Write, stdin};

fn main() {
    loop {
        // Read
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        stdin().read_line(&mut command);

        // Eval & Print
        println!("{}: command not found", command.trim());
    }

    io::stdout().flush().unwrap();
}
