use std::fmt;

use crate::ir::*;
use crate::lex::{ParseError, Tok};
use crate::x86::{Address, Reg};

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Ty::I64 => "i64",
        })
    }
}

impl fmt::Display for Opcode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.mnemonic())
    }
}

impl InstKind {
    fn opcode(&self) -> Opcode {
        match self {
            InstKind::Binary(op, ..) => Opcode::Binary(*op),
            InstKind::Ret(_) => Opcode::Ret,
        }
    }
}

impl Function {
    fn val(&self, v: Value) -> String {
        let data = self.value(v);
        match (&data.def, &data.name) {
            (ValueDef::Const(c), _) => c.to_string(),
            (_, Some(name)) => format!("%{name}"),
            (_, None) => format!("%v{}", v.index()),
        }
    }

    fn typed(&self, v: Value) -> String {
        format!("{} {}", self.value_ty(v), self.val(v))
    }

    fn inst_text(&self, inst: &Inst) -> String {
        let operands = match &inst.kind {
            InstKind::Binary(_, a, b) => format!("{}, {}", self.typed(*a), self.val(*b)),
            InstKind::Ret(v) => self.typed(*v),
        };
        let body = format!("{} {operands}", inst.kind.opcode());

        match inst.result {
            Some(r) => format!("{} = {body}", self.val(r)),
            None => body,
        }
    }
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "define {} @{}() {{", self.ret_ty, self.name)?;
        for (n, block) in self.blocks.iter().enumerate() {
            if n > 0 {
                writeln!(f)?;
            }
            writeln!(f, "{}:", block.name)?;
            for inst in &block.insts {
                writeln!(f, "  {}", self.inst_text(inst))?;
            }
        }
        writeln!(f, "}}")
    }
}

impl fmt::Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (n, func) in self.funcs.iter().enumerate() {
            if n > 0 {
                writeln!(f)?;
            }
            write!(f, "{func}")?;
        }
        Ok(())
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}: {}", self.pos.line, self.pos.col, self.msg)
    }
}

impl fmt::Display for Tok {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tok::Word(w) => write!(f, "`{w}`"),
            Tok::Local(n) => write!(f, "`%{n}`"),
            Tok::Global(n) => write!(f, "`@{n}`"),
            Tok::Int(n) => write!(f, "`{n}`"),
            Tok::Punct(c) => write!(f, "`{c}`"),
            Tok::Eof => write!(f, "end of file"),
        }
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
