#[allow(unused_imports)]
use std::io::{self, Write, stdin};
use std::process::Command;
use std::{collections::HashSet, env};
use std::{fs, os::unix::fs::PermissionsExt};

enum RawArgParseMode {
    None,
    SingleQuote,
    DoubleQuote,
}

// Parses the user's raw input, returning the command and arguments.
fn parse_input(raw_input: &String) -> (String, Vec<String>) {
    let parts: Vec<&str> = raw_input.split(" ").collect();

    // We take the first text up to the first whitespace as the command
    let command = parts[0].trim().to_string();

    // Get Args
    /*
     * Parse single quotes.
     * 1. Characters inside single quotes lose their meaning and are treated as normal characters.
     * 2. Consecutive white spaces within quotes are preserved.
     * 3. Quoted strings next to each other form a single argument.
     */
    let raw_all_args_str = parts[1..].join(" ");

    let mut parsed_args: Vec<String> = Vec::new();

    // walk each character in raw_all_args_str, building a new set of arguments.
    // when encountering first quote, enter quote mode
    // Encountering space if not in quoted mode, sets a flag to add a new arg upon next normal character
    let mut mode = RawArgParseMode::None;
    let mut is_escaped = false;
    let mut should_create_new_arg = true;
    let mut current_arg_option: Option<String> = None;

    // Cases:
    // 1. Quote mode or escaped character -> treat all characters as literal
    // 2. Not quote mode or not escaped character
    //      2a. is special character -> trigger mode
    //      2b. not special character -> treat as literal

    for c in raw_all_args_str.chars() {
        let mut treat_as_literal = false;

        // In Single Quote mode
        if let RawArgParseMode::SingleQuote = mode {
            if c == '\'' {
                mode = RawArgParseMode::None;
                continue;
            }
            treat_as_literal = true;
        }

        // In Double Quote mode
        if let RawArgParseMode::DoubleQuote = mode {
            if !is_escaped {
                if c == '\\' {
                    is_escaped = true;
                    continue;
                }

                if c == '"' {
                    mode = RawArgParseMode::None;
                    continue;
                }
            }

            treat_as_literal = true;
        }

        // In Escaped Mode
        if is_escaped {
            treat_as_literal = true;
            is_escaped = false;
        }

        // Handle special characters
        if !treat_as_literal {
            if c == '\\' {
                is_escaped = true;
                continue;
            }

            if c == '\'' {
                mode = RawArgParseMode::SingleQuote;
                continue;
            }

            if c == '"' {
                mode = RawArgParseMode::DoubleQuote;
                continue;
            }

            if c.is_whitespace() {
                should_create_new_arg = true;
                continue;
            }
        }

        // Treat as literal character.
        if should_create_new_arg {
            if let Some(current_arg) = &current_arg_option {
                parsed_args.push(current_arg.clone());
            }
            current_arg_option = Some(String::new());
            should_create_new_arg = false;
        }

        if let Some(current_arg) = &mut current_arg_option {
            current_arg.push(c);
        }
    }

    if let Some(current_arg) = current_arg_option {
        if !current_arg.is_empty() {
            parsed_args.push(current_arg.clone());
        }
    }

    let args: Vec<String> = parsed_args.clone();

    (command, args)
}

// Find file path in PATH to command
fn find_command_file_path(command: &str) -> Option<String> {
    // Check ENV path directories for command.
    let path = env::var("PATH").ok()?;

    for directory in env::split_paths(&path) {
        // Skip directories we can't read
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };

        // .flatten() filters out any read errors automatically
        for entry in entries.flatten() {
            let entry_path = entry.path();

            // Skip non-files
            if !entry_path.is_file() {
                continue;
            }

            // Skip files that don't match the command name
            if entry_path.file_name()? != command {
                continue;
            }

            // Check if the file has execute permissions (Unix)
            let Ok(metadata) = fs::metadata(&entry_path) else {
                continue;
            };

            let mode = metadata.permissions().mode();
            // Check if execute flag is set in owner, group, or others
            // 0o111 is the octal representation of binary 001 001 001
            if mode & 0o111 != 0 {
                return entry_path.to_str().map(|s| s.to_string());
            }
        }
    }

    None
}

fn run_command(command: &str, args: Vec<String>) -> Option<String> {
    if let Ok(output) = Command::new(command).args(args).output() {
        return Some(String::from_utf8_lossy(&output.stdout).to_string());
    } else {
        return None;
    }
}

fn handle_echo_command(args: Vec<String>) {
    // Strip surrounding brackets
    println!("{}", args.join(" "));
}

fn handle_type_command(args: Vec<String>, recognized_commands: &HashSet<&str>) {
    let joined_args = args.join(" ");
    let command_arg = joined_args.trim();

    if recognized_commands.contains(command_arg) {
        println!("{} is a shell builtin", command_arg)
    } else if let Some(command_file_path) = find_command_file_path(command_arg) {
        println!("{} is {}", command_arg, command_file_path);
    } else {
        println!("{}: not found", command_arg);
    }
}

fn handle_pwd_command() {
    println!("{}", env::current_dir().unwrap().display());
}

fn handle_cd_command(args: Vec<String>) {
    let path = args.join("");

    let target_path = if path == "~" {
        &env::var("HOME").unwrap()
    } else {
        &path
    };

    if let Err(_err) = std::env::set_current_dir(target_path) {
        println!("cd: {}: No such file or directory", &path);
    }
}

fn main() {
    let mut recognized_commands: HashSet<&str> = HashSet::new();

    recognized_commands.insert("exit");
    recognized_commands.insert("echo");
    recognized_commands.insert("pwd");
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
            handle_echo_command(args);
        } else if command == "type" {
            handle_type_command(args, &recognized_commands);
        } else if command == "pwd" {
            handle_pwd_command();
        } else if command == "cd" {
            handle_cd_command(args);
        } else if let Some(command_output) = run_command(&command, args) {
            print!("{}", command_output);
        } else {
            println!("{}: command not found", command);
        }
    }

    io::stdout().flush().unwrap();
}
