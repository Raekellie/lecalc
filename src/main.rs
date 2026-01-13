#![allow(unused)]
use std::env;
use std::io::{self, Write};

mod parser;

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

    // If the program is to run only once, check if there was an error, and exit with an appropriate
    // error code.  Otherwise, ignore the error and repeat until exited
    let res = run(input);

    if !repeat {
        match res {
            Ok(_) => std::process::exit(0),
            Err(_) => std::process::exit(1),
        }
        unreachable!();
    }
    loop {
        run(expect_input());
    }
}

fn run(input: String) -> Result<(), ()> {
    dbg!(&input);
    match parser::calculate(input) {
        Ok(v) => {
            println!("{}", v);
            Ok(())
        }
        Err(e) => {
            println!("[ERR]: {}", &e);
            Err(())
        }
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
    }

    buffer
}
