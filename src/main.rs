mod lexer;
mod parser;

use std::env;
use std::io::{self, IsTerminal, Read};
use std::process;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!("Caltrust v{}", VERSION);
    println!("A fast, zero-dependency command-line calculator.\n");
    println!("USAGE:");
    println!("    caltrust <expression>");
    println!("    echo \"<expression>\" | caltrust\n");
    println!("EXAMPLES:");
    println!("    caltrust 15000 + 2500 * 2");
    println!("    caltrust \"(10 + 5) / 3\"");
    println!("    caltrust 2 ^ 10");
    println!("    echo \"50000 * 1.11\" | caltrust\n");
    println!("OPTIONS:");
    println!("    -h, --help       Print help information");
    println!("    -V, --version    Print version information");
}

fn format_result(val: f64) -> String {
    if val.is_infinite() {
        return if val.is_sign_positive() {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        };
    }

    if val.is_nan() {
        return "NaN".to_string();
    }

    let clean_val = if val == 0.0 { 0.0 } else { val };

    if clean_val != 0.0 && (clean_val.abs() >= 1e15 || clean_val.abs() < 1e-10) {
        return format!("{:e}", clean_val);
    }

    if clean_val.fract() == 0.0 {
        format!("{:.0}", clean_val)
    } else {
        format!("{:.10}", clean_val)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

fn run(expr: &str) -> Result<String, String> {
    let tokens = lexer::tokenize(expr)?;
    let result = parser::evaluate(tokens)?;
    Ok(format_result(result))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        if !io::stdin().is_terminal() {
            let mut buffer = String::new();
            if io::stdin().read_to_string(&mut buffer).is_ok() && !buffer.trim().is_empty() {
                match run(buffer.trim()) {
                    Ok(output) => {
                        println!("{}", output);
                        return;
                    }
                    Err(err) => {
                        eprintln!("Error: {}", err);
                        process::exit(1);
                    }
                }
            }
        }
        print_help();
        process::exit(1);
    }

    if args.len() == 1 {
        match args[0].as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "-V" | "--version" => {
                println!("caltrust {}", VERSION);
                return;
            }
            _ => {}
        }
    }

    let expression = args.join(" ");

    match run(&expression) {
        Ok(output) => println!("{}", output),
        Err(err) => {
            eprintln!("Error: {}", err);
            process::exit(1);
        }
    }
}
