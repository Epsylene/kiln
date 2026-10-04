use crate::asm::{emit, Asm};
use crate::ir::*;

pub fn emit_module(module: &Module) -> String {
    let mut a = Asm::new();
    
    emit!(a, ".intel_syntax noprefix");
    emit!(a, ".text");
    for func in &module.funcs {
        emit_function(func, &mut a);
    }
    emit!(a, "");
    emit!(a, ".section .note.GNU-stack,\"\",@progbits");

    a.finish()
}

fn emit_function(func: &Function, a: &mut Asm) {
    let name = &func.name;
    emit!(a, "");
    emit!(a, ".globl {name}");
    emit!(a, ".type {name}, @function");
    emit!(a, "{name}:");
    for block in &func.blocks {
        for inst in &block.insts {
            emit_inst(inst, a);
        }
    }
    emit!(a, ".size {name}, .-{name}");
}

fn emit_inst(inst: &InstKind, a: &mut Asm) {
    match inst {
        InstKind::Ret(n) => {
            emit!(a, "mov rax, {n}"); // return value
            emit!(a, "ret");
        }
    }
}
