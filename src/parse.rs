use crate::lex::*;
use crate::ir::*;

use std::collections::HashMap;

struct Parser {
    toks: Vec<(Tok, Pos)>,
    at: usize,
}

struct Scope {
    func: Function,
    names: HashMap<String, Value>,
}

impl Scope {
    /// Give the value `v` the name `%name`.
    fn define(&mut self, name: String, v: Value, pos: Pos) -> PResult<()> {
        if self.names.contains_key(&name) {
            return err(pos, format!("`%{name}` is defined twice"));
        }
        self.func.set_name(v, &name);
        self.names.insert(name, v);
        Ok(())
    }

    /// Get the value attached to `%name` with type `ty`.
    fn lookup(&self, name: &str, ty: Ty, pos: Pos) -> PResult<Value> {
        let Some(&v) = self.names.get(name) else {
            return err(pos, format!("use of undefined value `%{name}`"));
        };
        let vty = self.func.value_ty(v);
        if vty != ty {
            return err(pos, format!("`%{name}` has type {vty}, but is used as {ty}"));
        }
        Ok(v)
    }
}

fn err<T>(pos: Pos, msg: String) -> PResult<T> {
    Err(ParseError { pos, msg })
}

pub fn parse_module(src: &str) -> PResult<Module> {
    let mut p = Parser { toks: lex(src)?, at: 0 };
    let mut module = Module::default();

    while p.peek() != &Tok::Eof {
        let pos = p.pos();
        let func = p.parse_function()?;
        if module.get(&func.name).is_some() {
            return err(pos, format!("function `@{}` is defined twice", func.name));
        }
        module.funcs.push(func);
    }
    
    Ok(module)
}

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.at].0
    }

    fn peek_at(&self, k: usize) -> &Tok {
        &self.toks[(self.at + k).min(self.toks.len() - 1)].0
    }

    fn pos(&self) -> Pos {
        self.toks[self.at].1
    }

    fn next(&mut self) -> Tok {
        let t = self.toks[self.at].0.clone();
        if t != Tok::Eof {
            self.at += 1;
        }
        t
    }

    fn error<T>(&self, msg: String) -> PResult<T> {
        err(self.pos(), msg)
    }

    fn eat_word(&mut self, w: &str) -> bool {
        if matches!(self.peek(), Tok::Word(x) if x == w) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn eat_punct(&mut self, c: char) -> bool {
        if self.peek() == &Tok::Punct(c) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn expect_word(&mut self, w: &str) -> PResult<()> {
        if self.eat_word(w) {
            Ok(())
        } else {
            self.error(format!("expected `{w}`, found {}", self.peek()))
        }
    }

    fn expect_punct(&mut self, c: char) -> PResult<()> {
        if self.eat_punct(c) {
            Ok(())
        } else {
            self.error(format!("expected `{c}`, found {}", self.peek()))
        }
    }

    fn expect_global(&mut self) -> PResult<String> {
        match self.peek().clone() {
            Tok::Global(n) => {
                self.at += 1;
                Ok(n)
            }
            t => self.error(format!("expected a function name like `@f`, found {t}")),
        }
    }

    fn expect_type(&mut self) -> PResult<Ty> {
        let ty = match self.peek() {
            Tok::Word(w) => match w.as_str() {
                "i64" => Ty::I64,
                _ => return self.error(format!("unknown type `{w}` (kiln knows i64)")),
            },
            t => return self.error(format!("expected a type, found {t}")),
        };
        self.at += 1;
        Ok(ty)
    }

    fn expect_opcode(&mut self) -> PResult<Opcode> {
        let pos = self.pos();
        match self.next() {
            // opcode ...
            Tok::Word(w) => match Opcode::from_mnemonic(&w) {
                Some(op) => Ok(op),
                None => err(pos, format!("unknown instruction `{w}`")),
            },
            // ? ...
            t => err(pos, format!("expected an instruction, found {t}")),
        }
    }

    fn parse_function(&mut self) -> PResult<Function> {
        self.expect_word("define")?;
        let ret_ty = self.expect_type()?;
        let name = self.expect_global()?;
        self.expect_punct('(')?;
        self.expect_punct(')')?;

        let mut scope = Scope { func: Function::new(&name, ret_ty), names: HashMap::new() };

        self.expect_punct('{')?;
        loop {
            self.parse_block(&mut scope)?;
            if self.eat_punct('}') {
                break;
            }
        }

        Ok(scope.func)
    }

    fn parse_block(&mut self, scope: &mut Scope) -> PResult<()> {
        let label = match (self.peek().clone(), self.peek_at(1)) {
            (Tok::Word(w), Tok::Punct(':')) => w,
            (t, _) => return self.error(format!("expected a block label like `entry:`, found {t}")),
        };
        if scope.func.blocks.iter().any(|b| b.name == label) {
            return self.error(format!("block `{label}` is defined twice"));
        }
        self.at += 2;

        let mut insts = Vec::new();
        loop {
            let inst = self.parse_inst(scope)?;
            let done = inst.kind.is_terminator();
            insts.push(inst);
            if done {
                break;
            }
        }
        scope.func.blocks.push(Block { name: label, insts });

        Ok(())
    }

    fn parse_inst(&mut self, scope: &mut Scope) -> PResult<Inst> {
        let def = match (self.peek().clone(), self.peek_at(1)) {
            // %name = ...
            (Tok::Local(n), Tok::Punct('=')) => {
                let pos = self.pos();
                self.at += 2;
                Some((n, pos))
            }
            // %name without `=`
            (Tok::Local(n), _) => return self.error(format!("expected `=` after `%{n}`")),
            // opcode ...
            _ => None,
        };

        // %name = opcode ... | opcode ...
        let pos = self.pos();
        let opcode = self.expect_opcode()?;
        let (kind, res_ty) = self.parse_operands(opcode, scope)?;
        let inst = scope.func.new_inst(kind, res_ty);

        match (def, inst.result) {
            // %b = mul i64 ...
            (Some((n, npos)), Some(v)) => scope.define(n, v, npos)?,
            // %r = ret i64 ... (error, no result)
            (Some((n, npos)), None) => {
                return err(npos, format!("`{opcode}` doesn't produce a value; nothing can be attached to `%{n}`"));
            }
            // mul i64 ... (error, no name)
            (None, Some(_)) => {
                return err(pos, format!("the result of `{opcode}` must be given a name, as in `%x = {opcode} ...`"));
            }
            // ret i64 %d
            (None, None) => {}
        }

        Ok(inst)
    }

    fn parse_operands(&mut self, opcode: Opcode, scope: &mut Scope) -> PResult<(InstKind, Option<Ty>)> {
        match opcode {
            // mul i64 %a, %b
            Opcode::Binary(op) => {
                let ty = self.expect_type()?;
                let a = self.parse_operand(scope, ty)?;
                self.expect_punct(',')?;
                let b = self.parse_operand(scope, ty)?;
                Ok((InstKind::Binary(op, a, b), Some(ty)))
            }
            // ret i64 %v
            Opcode::Ret => {
                let tpos = self.pos();
                let ty = self.expect_type()?;
                let ret_ty = scope.func.ret_ty;
                if ty != ret_ty {
                    return err(tpos, format!("returning {ty} from a function that returns {ret_ty}"));
                }
                let v = self.parse_operand(scope, ty)?;
                Ok((InstKind::Ret(v), None))
            }
        }
    }

    fn parse_operand(&mut self, scope: &mut Scope, ty: Ty) -> PResult<Value> {
        let pos = self.pos();
        match self.next() {
            Tok::Local(n) => scope.lookup(&n, ty, pos),
            Tok::Int(c) => Ok(scope.func.get_const(ty, c)),
            t => err(pos, format!("expected a {ty} operand, found {t}")),
        }
    }
}
