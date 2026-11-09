use std::{collections::HashMap, fmt};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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

#[derive(Clone, Copy)]
pub struct Value(u32);

impl Value {
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

pub enum ValueDef {
    Inst,
    Const(i64),
}

pub struct ValueData {
    pub ty: Ty,
    pub def: ValueDef,
    pub name: Option<String>,
}

#[derive(Clone, Copy)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
}

impl BinOp {
    pub const ALL: [BinOp; 3] = [BinOp::Add, BinOp::Sub, BinOp::Mul];

    pub fn mnemonic(self) -> &'static str {
        match self {
            BinOp::Add => "add",
            BinOp::Sub => "sub",
            BinOp::Mul => "mul",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Opcode {
    Binary(BinOp),
    Ret,
}

impl Opcode {
    pub fn all() -> impl Iterator<Item = Opcode> {
        BinOp::ALL.into_iter().map(Opcode::Binary).chain([Opcode::Ret])
    }

    pub fn mnemonic(self) -> &'static str {
        match self {
            Opcode::Binary(op) => op.mnemonic(),
            Opcode::Ret => "ret",
        }
    }

    pub fn from_mnemonic(s: &str) -> Option<Opcode> {
        Opcode::all().find(|op| op.mnemonic() == s)
    }
}

impl fmt::Display for Opcode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.mnemonic())
    }
}

pub enum InstKind {
    Binary(BinOp, Value, Value),
    Ret(Value),
}

impl InstKind {
    pub fn opcode(&self) -> Opcode {
        match self {
            InstKind::Binary(op, ..) => Opcode::Binary(*op),
            InstKind::Ret(_) => Opcode::Ret,
        }
    }

    pub fn is_terminator(&self) -> bool {
        matches!(self, InstKind::Ret(_))
    }
}

pub struct Inst {
    pub kind: InstKind,
    pub result: Option<Value>,
}

pub struct Block {
    pub name: String,
    pub insts: Vec<Inst>,
}

pub struct Function {
    pub name: String,
    pub ret_ty: Ty,
    pub values: Vec<ValueData>,
    pub blocks: Vec<Block>,
    consts: HashMap<(Ty, i64), Value>,
}

impl Function {
    pub fn new(name: &str, ret_ty: Ty) -> Function {
        Function {
            name: name.to_string(),
            ret_ty,
            values: Vec::new(),
            blocks: Vec::new(),
            consts: HashMap::new(),
        }
    }

    pub fn add_value(&mut self, ty: Ty, def: ValueDef) -> Value {
        self.values.push(ValueData { ty, def, name: None });
        Value(self.values.len() as u32 - 1)
    }

    pub fn value(&self, v: Value) -> &ValueData {
        &self.values[v.index()]
    }

    pub fn value_ty(&self, v: Value) -> Ty {
        self.value(v).ty
    }

    pub fn as_const(&self, v: Value) -> Option<i64> {
        match self.value(v).def {
            ValueDef::Const(c) => Some(c),
            _ => None,
        }
    }

    pub fn get_const(&mut self, ty: Ty, n: i64) -> Value {
        if let Some(&v) = self.consts.get(&(ty, n)) {
            return v;
        }
        let v = self.add_value(ty, ValueDef::Const(n));
        self.consts.insert((ty, n), v);
        v
    }

    pub fn set_name(&mut self, v: Value, name: &str) {
        self.values[v.index()].name = Some(name.to_string());
    }

    pub fn new_inst(&mut self, kind: InstKind, ty: Option<Ty>) -> Inst {
        let result = ty.map(|ty| self.add_value(ty, ValueDef::Inst));
        Inst { kind, result }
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