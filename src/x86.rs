use crate::asm::Asm;
use crate::ir::{self, Value, ValueDef};

#[derive(Clone, Copy)]
pub enum Reg {
    Rax,
    Rcx,
    Rbp,
    Rsp,
}

pub struct Address {
    pub base: Reg,
    pub offset: i64,
}

pub enum BinOp {
    Add,
    Sub,
    Mul,
}

pub enum Inst {
    LoadImm { dst: Reg, value: i64 },           // mov dst, value
    Load { dst: Reg, addr: Address },           // mov dst, qword ptr addr
    Store { addr: Address, src: Reg },          // mov qword ptr addr, src
    Copy { dst: Reg, src: Reg },                // mov dst, src
    Binary { op: BinOp, dst: Reg, src: Reg },   // add dst, src
    SubImm { dst: Reg, value: i64 },            // sub dst, value
    Push(Reg),                                  // push reg
    Leave,                                      // leave
    Ret,                                        // ret
}

pub struct Function {
    pub name: String,
    pub insts: Vec<Inst>,
}

pub fn emit_module(module: &ir::Module) -> String {
    let mut a = Asm::new();
    for func in &module.funcs {
        a.function(&FuncGen::new(func).lower());
    }
    a.finish()
}

struct Frame {
    slot: Vec<Option<i64>>,
    size: i64,
}

impl Frame {
    fn new(func: &ir::Function) -> Frame {
        let mut frame = Frame { slot: vec![None; func.values.len()], size: 0 };

        // Layout: 8 bytes per non-constant value
        for (i, data) in func.values.iter().enumerate() {
            if !matches!(data.def, ValueDef::Const(_)) {
                frame.slot[i] = Some(frame.reserve(8));
            }
        }

        // Align to 16 bytes
        frame.size = (frame.size + 15) & !15;
        frame
    }

    fn reserve(&mut self, bytes: i64) -> i64 {
        self.size += (bytes + 7) & !7;
        -self.size
    }
}

struct FuncGen<'a> {
    func: &'a ir::Function,
    frame: Frame,
    insts: Vec<Inst>,
}

impl<'a> FuncGen<'a> {
    fn new(func: &'a ir::Function) -> FuncGen<'a> {
        FuncGen { func, frame: Frame::new(func), insts: Vec::new() }
    }

    fn load(&mut self, dst: Reg, v: Value) {
        let inst = match self.func.as_const(v) {
            Some(value) => Inst::LoadImm { dst, value },
            None => {
                let offset = self.frame.slot[v.index()].unwrap();
                Inst::Load { dst, addr: Address { base: Reg::Rbp, offset } }
            }
        };
        self.emit(inst);
    }

    fn store(&mut self, v: Value, src: Reg) {
        let offset = self.frame.slot[v.index()].unwrap();
        self.emit(Inst::Store { addr: Address { base: Reg::Rbp, offset }, src });
    }

    fn lower(mut self) -> Function {
        self.emit(Inst::Push(Reg::Rbp));
        self.emit(Inst::Copy { dst: Reg::Rbp, src: Reg::Rsp });
        if self.frame.size > 0 {
            self.emit(Inst::SubImm { dst: Reg::Rsp, value: self.frame.size });
        }

        for block in &self.func.blocks {
            for inst in &block.insts {
                self.inst(inst);
            }
        }
        Function { name: self.func.name.clone(), insts: self.insts }
    }

    fn inst(&mut self, inst: &ir::Inst) {
        match &inst.kind {
            ir::InstKind::Binary(op, a, b) => {
                self.load(Reg::Rax, *a);
                self.load(Reg::Rcx, *b);
                let op = match op {
                    ir::BinOp::Add => BinOp::Add,
                    ir::BinOp::Sub => BinOp::Sub,
                    ir::BinOp::Mul => BinOp::Mul,
                };
                self.emit(Inst::Binary { op, dst: Reg::Rax, src: Reg::Rcx });
                self.store(inst.result.unwrap(), Reg::Rax);
            }
            ir::InstKind::Ret(v) => {
                self.load(Reg::Rax, *v);
                self.emit(Inst::Leave);
                self.emit(Inst::Ret);
            }
        }
    }

    fn emit(&mut self, inst: Inst) {
        self.insts.push(inst);
    }
}
