use std::fmt;

#[derive(PartialEq, Eq)]
pub enum Ty {
    I64,
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Ty::I64 => "i64",
        })
    }
}

pub enum InstKind {
    Ret(i64),
}

impl InstKind {
    pub fn is_terminator(&self) -> bool {
        matches!(self, InstKind::Ret(_))
    }
}

pub struct BlockData {
    pub name: String,
    pub insts: Vec<InstKind>,
}

pub struct Function {
    pub name: String,
    pub ret_ty: Ty,
    pub blocks: Vec<BlockData>,
}

impl Function {
    fn inst_text(&self, inst: &InstKind) -> String {
        match inst {
            InstKind::Ret(n) => format!("ret {} {n}", self.ret_ty),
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

#[derive(Default)]
pub struct Module {
    pub funcs: Vec<Function>,
}

impl Module {
    pub fn get(&self, name: &str) -> Option<&Function> {
        self.funcs.iter().find(|f| f.name == name)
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