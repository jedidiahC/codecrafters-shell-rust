#[allow(unused_imports)]
use std::io::{self, Write, stdin};

fn main() {
    print!("$ ");
    io::stdout().flush().unwrap();

    let mut command = String::new();
    stdin().read_line(&mut command);
    println!("{}: command not found", command.trim());

    io::stdout().flush().unwrap();
}
