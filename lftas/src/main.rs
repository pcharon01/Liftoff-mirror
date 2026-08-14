use std::fs::File;
use std::io::{Read, BufWriter};
use std::path::PathBuf;

use clap::Parser;

mod lexer;
mod parser;
mod opcodes;

#[derive(Parser)]
struct CliOptions {
    /// If present, output the compiled binary to OUTPUTFILENAME
    #[arg(short = 'o')]
    output_file_name: Option<PathBuf>,

    /// If present, prints the state of the parser FSM
    #[arg(short = 'd')]
    print_state: bool,

    /// Liftoff assembly program to compile
    input_file_name: PathBuf
}

fn main() {
    let cli_options = CliOptions::parse();
    let input_file_name = cli_options.input_file_name;

    let output_file_name = match cli_options.output_file_name {
        Some(filename) => filename,
        _ => {
            let mut output_file_name = input_file_name.clone();
            output_file_name.set_extension("bin");
            output_file_name
        }
    };

    if cli_options.print_state {
        println!("Input file: {}", input_file_name.display());
        println!("Output file: {}", output_file_name.display());
    }

    let mut input_file = match File::open(&input_file_name) {
        Ok(file) => file,
        Err(err) => {
            eprintln!("Failed to open {}: {}", input_file_name.display(), err);
            std::process::exit(0);
        }
    };

    let mut input_buffer = String::new();
    if let Err(err) = input_file.read_to_string(&mut input_buffer) {
        eprintln!("Failed to read {}: {}", input_file_name.display(), err);
    }

    let output_file = match File::create(&output_file_name) {
        Ok(file) => file,
        Err(err) => {
            eprintln!(
                "Failed to create {}: {}",
                output_file_name.display(),
                err
            );
            std::process::exit(0);
        }
    };

    let mut output_buffer = BufWriter::new(output_file);

    let mut p = parser::Parser::new(
        &input_buffer,
        &mut output_buffer,
        cli_options.print_state
    );

    if let Err(message) = p.parse() {
        eprintln!("{message}");
    } else {
        if cli_options.print_state {
            println!("Compilation terminated without error")
        }
    }
}
