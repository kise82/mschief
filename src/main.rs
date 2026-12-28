use std::{
    fs,
    io::{self, BufRead},
    path::PathBuf,
    process,
};

use clap::Parser;
use mschief::lexer::Lexer;

#[derive(Parser)]
enum Args {
    LexerTest { file: Option<PathBuf> },
}

fn main() {
    let args = Args::parse();

    match args {
        Args::LexerTest { ref file } => {
            let script = read_file_or_stdin(file);
            let mut lexer = Lexer::new(&script);

            let mut line = 0;
            if let Some(token) = lexer.next() {
                line = lexer.line();
                print!("{line:3} {token:?}");
            }

            while let Some(token) = lexer.next() {
                if line != lexer.line() {
                    line = lexer.line();
                    print!("\n{line:3}")
                }
                print!(" {token:?}");
            }
        }
    }
}

fn read_file_or_stdin(path: &Option<PathBuf>) -> String {
    if let Some(path) = path {
        fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("Error: {e}");
            process::exit(1);
        })
    } else {
        let mut data = String::with_capacity(8_192);
        let mut handle = io::stdin().lock();
        while let Ok(n) = handle.read_line(&mut data)
            && n > 0
        {}
        data
    }
}
