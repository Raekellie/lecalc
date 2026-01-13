#![allow(unused)]
use std::env;
use std::io::{self, Write};

fn main() {
    // Use the first argument, if supplied, as the input. Otherwise, expect for user input via stdin
    // If the former, return afterwards. Otherwise, repeat the program
    let args: Vec<String> = env::args().collect();
    let (input, repeat): (String, bool) = match args.len() {
        2 => (args[1].clone(), false),
        1 => (expect_input(), true),
        _ => {
            println!("Usage: lecalc \"expression\". Alternatively, input expressions at runtime.");
            std::process::exit(1);
        }
    };

    while repeat {
        let input = expect_input();
        todo!(); // Parsing...
    }
}

fn expect_input() -> String {
    let mut buffer = String::new();
    let stdin = io::stdin();

    while buffer.is_empty() {
        print!("> ");
        io::stdout().flush().unwrap(); // Flushing the stdout is necessary so that the print!() will display without a newline
        stdin.read_line(&mut buffer).unwrap();

        buffer = buffer.trim().to_string();
        if buffer.is_empty() {
            buffer = String::new();
        }
    }

    buffer
}
