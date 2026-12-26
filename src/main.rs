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
        Args::LexerTest { file } => {
            let script = if let Some(path) = file {
                fs::read_to_string(path).unwrap_or_else(|e| {
                    eprintln!("Error: {e}");
                    process::exit(1);
                })
            } else {
                let mut script = String::with_capacity(8_192);
                let mut handle = io::stdin().lock();
                while let Ok(n) = handle.read_line(&mut script)
                    && n > 0
                {}
                script
            };

            let mut lexer = Lexer::new(&script);
            let mut line = 0;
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
