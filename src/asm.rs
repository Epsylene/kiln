use std::fmt;

use crate::x86::{Address, BinOp, Function, Inst, Reg};

macro_rules! emit {
    ($asm:expr, $($fmt:tt)*) => {
        $asm.line(format_args!($($fmt)*))
    };
}

const INDENT: &str = "    ";
const MNEMONIC_WIDTH: usize = 7;

#[derive(Default)]
pub struct Asm {
    out: String,
}

impl Asm {
    pub fn new() -> Asm {
        let mut a = Asm::default();
        emit!(a, ".intel_syntax noprefix");
        emit!(a, ".text");
        a
    }

    pub fn function(&mut self, func: &Function) {
        let name = &func.name;
        emit!(self, "");
        emit!(self, ".globl {name}");
        emit!(self, ".type {name}, @function");
        emit!(self, "{name}:");
        for inst in &func.insts {
            self.inst(inst);
        }
        emit!(self, ".size {name}, .-{name}");
    }

    fn inst(&mut self, inst: &Inst) {
        match inst {
            Inst::LoadImm { dst, value } => emit!(self, "mov {dst}, {value}"),
            Inst::Load { dst, addr } => emit!(self, "mov {dst}, qword ptr {addr}"),
            Inst::Store { addr, src } => emit!(self, "mov qword ptr {addr}, {src}"),
            Inst::Copy { dst, src } => emit!(self, "mov {dst}, {src}"),
            Inst::Binary { op, dst, src } => {
                let mnemonic = match op {
                    BinOp::Add => "add",
                    BinOp::Sub => "sub",
                    BinOp::Mul => "imul",
                };
                emit!(self, "{mnemonic} {dst}, {src}");
            }
            Inst::SubImm { dst, value } => emit!(self, "sub {dst}, {value}"),
            Inst::Push(reg) => emit!(self, "push {reg}"),
            Inst::Leave => emit!(self, "leave"),
            Inst::Ret => emit!(self, "ret"),
        }
    }

    fn line(&mut self, args: fmt::Arguments) {
        let text = args.to_string();
        let text = text.trim();
        if text.ends_with(':') {
            self.out.push_str(text);
        } else if !text.is_empty() {
            self.out.push_str(INDENT);
            match text.split_once(char::is_whitespace) {
                Some((op, operands)) => {
                    let operands = operands.trim_start();
                    self.out.push_str(&format!("{op:<MNEMONIC_WIDTH$} {operands}"));
                }
                None => self.out.push_str(text),
            }
        }
        self.out.push('\n');
    }

    pub fn finish(mut self) -> String {
        emit!(self, "");
        emit!(self, ".section .note.GNU-stack,\"\",@progbits");
        self.out
    }
}

impl fmt::Display for Reg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Reg::Rax => "rax",
            Reg::Rcx => "rcx",
            Reg::Rbp => "rbp",
            Reg::Rsp => "rsp",
        })
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}{:+}]", self.base, self.offset)
    }
}
