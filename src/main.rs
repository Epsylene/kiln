mod ir;
mod lex;
mod parse;

use std::process::exit;

fn usage() -> ! {
    eprintln!("usage: kiln fmt <file.ll>   parse and print back");
    exit(2);
}

fn read_module(path: &str) -> ir::Module {
    let src = std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("kiln: cannot read {path}: {e}");
        exit(1);
    });
    parse::parse_module(&src).unwrap_or_else(|e| {
        eprintln!("{path}:{e}");
        exit(1);
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["fmt", path] => print!("{}", read_module(path)),
        _ => usage(),
    }
}
