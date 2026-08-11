mod lexer;
mod parser;

use clap::Parser;

use std::fs::File;
use std::path::PathBuf;

#[derive(Parser)]
struct CliOptions {
    /// If present, output the compiled binary to OUTPUTFILENAME
    #[arg(short = 'o')]
    outputfilename: Option<PathBuf>,

    /// If present, print the states of the parser FSM
    #[arg(long, short)]
    debug: bool,

    /// Liftoff assembly program to compile
    inputfilename: PathBuf
}

fn main() {
    let cli_options = CliOptions::parse();
    let input_filename = cli_options.inputfilename;

    let output_filename = match cli_options.outputfilename {
        Some(filename) => filename,
        _ => {
            let mut output_filename = input_filename.clone();
            output_filename.set_extension("bin");
            output_filename
        }
    };

    if cli_options.debug {
        println!("Input file: {}", input_filename.display());
        println!("Output file: {}", output_filename.display());
    }

    let input_file = File::open(input_filename).unwrap();
    let output_file = File::create(output_filename).unwrap();

    let mut p = parser::Parser::new(input_file, output_file, cli_options.debug);

    p.parse();
}
