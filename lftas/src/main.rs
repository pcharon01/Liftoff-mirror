mod lexer;
mod parser;

use clap::Parser;
use std::fs::File;

#[derive(Parser)]
struct CliOptions {
    #[arg(short='o')]
    outputfilename: Option<String>,

    #[arg(long, short)]
    debug: bool,

    inputfilename: String
}

fn main() {
    let cli_options = CliOptions::parse();
    let input_filename = cli_options.inputfilename;

    let output_filename = match cli_options.outputfilename {
        Some(filename) => filename,
        _ => input_filename.clone() + ".bin"
    };

    if cli_options.debug {
        println!("Input file: {input_filename}");
        println!("Output file: {output_filename}");
    }

    let input_file = File::open(input_filename).unwrap();
    let output_file = File::create(output_filename).unwrap();

    let mut p = parser::Parser::new(input_file, output_file, cli_options.debug);

    p.parse();
}
