mod asm;
mod display;
mod ir;
mod lex;
mod parse;
mod x86;

use std::path::Path;
use std::process::{exit, Command};

fn usage() -> ! {
    eprintln!("usage: kiln fmt <file.ll>              parse and print back");
    eprintln!("       kiln asm <file.ll>              print x86-64 assembly");
    eprintln!("       kiln build <file.ll> [-o exe]   compile and link a native executable");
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

fn build(path: &str, exe: Option<&str>) {
    let module = read_module(path);
    let asm = x86::emit_module(&module);
    let default_exe = Path::new(path).with_extension("");
    let exe = exe.map(Path::new).unwrap_or(&default_exe);
    let asm_path = exe.with_extension("s");
    std::fs::write(&asm_path, asm).expect("cannot write assembly file");
    
    let status = Command::new("cc")
        .arg("-o")
        .arg(exe)
        .arg(&asm_path)
        .status()
        .expect("cannot run `cc`");
    
    if !status.success() {
        eprintln!("kiln: assembling/linking failed");
        exit(1);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["fmt", path] => print!("{}", read_module(path)),
        ["asm", path] => print!("{}", x86::emit_module(&read_module(path))),
        ["build", path] => build(path, None),
        ["build", path, "-o", exe] => build(path, Some(exe)),
        _ => usage(),
    }
}