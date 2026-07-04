mod lexer;
mod parser;

use clap::Parser;
use std::fs::File;

use peekread::BufPeekReader;

use crate::lexer::{Lexer, LexerToken};

#[derive(Parser)]
struct CliOptions {
    #[arg(short='o')]
    outputfilename: Option<String>,

    inputfilename: String
}

fn main() {
    let cli_options = CliOptions::parse();
    let input_filename = cli_options.inputfilename;

    let output_filename = match cli_options.outputfilename {
        Some(filename) => filename,
        _ => input_filename.clone() + ".vcex"
    };

    println!("Input file: {input_filename}");
    println!("Output file: {output_filename}");

    // let f = File::open(input_filename).unwrap();
    // let mut lex = Lexer::new(BufPeekReader::new(f));

    // loop {
    //     let t = lex.next_token();

    //     println!("Found token: {:?}", t);

    //     if t == LexerToken::None || t == LexerToken::Error {
    //         break;
    //     }
    // }

    let input_file = File::open(input_filename).unwrap();
    let output_file = File::create(output_filename).unwrap();

    let mut p = parser::Parser::new(input_file, output_file);

    p.parse();
}
