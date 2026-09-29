use crate::lex::*;
use crate::ir::*;

struct Parser {
    toks: Vec<(Tok, Pos)>,
    at: usize,
}

pub fn parse_module(src: &str) -> PResult<Module> {
    let mut p = Parser { toks: lex(src)?, at: 0 };
    let mut module = Module::default();

    while p.peek() != &Tok::Eof {
        let pos = p.pos();
        let func = p.parse_function()?;
        if module.get(&func.name).is_some() {
            return Err(ParseError { pos, msg: format!("function `@{}` is defined twice", func.name) });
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
        Err(ParseError { pos: self.pos(), msg })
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

    fn expect_int(&mut self) -> PResult<i64> {
        match self.peek().clone() {
            Tok::Int(n) => {
                self.at += 1;
                Ok(n)
            }
            t => self.error(format!("expected an integer, found {t}")),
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

    fn parse_function(&mut self) -> PResult<Function> {
        self.expect_word("define")?;
        let ret_ty = self.expect_type()?;
        let name = self.expect_global()?;
        self.expect_punct('(')?;
        self.expect_punct(')')?;
        let mut func = Function { name, ret_ty, blocks: Vec::new() };
        self.expect_punct('{')?;
        loop {
            self.parse_block(&mut func)?;
            if self.eat_punct('}') {
                break;
            }
        }
        Ok(func)
    }

    fn parse_block(&mut self, func: &mut Function) -> PResult<()> {
        let label = match (self.peek().clone(), self.peek_at(1)) {
            (Tok::Word(w), Tok::Punct(':')) => w,
            (t, _) => return self.error(format!("expected a block label like `entry:`, found {t}")),
        };
        if func.blocks.iter().any(|b| b.name == label) {
            return self.error(format!("block `{label}` is defined twice"));
        }
        self.at += 2;

        let mut insts = Vec::new();
        loop {
            let inst = self.parse_inst(func)?;
            let done = inst.is_terminator();
            insts.push(inst);
            if done {
                break;
            }
        }
        func.blocks.push(BlockData { name: label, insts });
        
        Ok(())
    }

    fn parse_inst(&mut self, func: &Function) -> PResult<InstKind> {
        let pos = self.pos();
        let opcode = match self.next() {
            Tok::Word(w) => w,
            t => return Err(ParseError { pos, msg: format!("expected an instruction, found {t}") }),
        };
        
        match opcode.as_str() {
            "ret" => {
                let tpos = self.pos();
                let ty = self.expect_type()?;
                if ty != func.ret_ty {
                    let msg = format!("returning {ty} from a function that returns {}", func.ret_ty);
                    return Err(ParseError { pos: tpos, msg });
                }
                Ok(InstKind::Ret(self.expect_int()?))
            }
            _ => Err(ParseError { pos, msg: format!("unknown instruction `{opcode}`") }),
        }
    }
}