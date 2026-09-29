# I. From text to machine code

- [1. Reading a program](#1-reading-a-program)
  - [Lexing](#lexing)
  - [Parsing](#parsing)

## 1. Reading a program

The objective of our compiler is to read LLVM IR text and turn it into machine code. For this, we will need some IR text to compile in the first place. Let's write our first very simple program under `examples/ret.ll`:

```llvm
define i64 @main() {
entry:
    ret i64 42
}
```

Let's read the program piece by piece:

- `define i64 @main()` defines a function named `main` that takes no parameters and returns a 64-bit integer (`i64`).
- The body, between braces, is a list of **basic blocks**. A block starts with a label (`entry:`) and contains instructions that run one after the other.
- Every block ends with exactly one **terminator**, an instruction that says where control goes next. `ret i64 42` is the simplest: leave the function, returning the constant 42.

All this program does, then, is return the (64-bit) integer `42`. We can check this by compiling with `clang` and looking at the return code:

```bash
$ clang -Wno-override-module examples/ret.ll -o /tmp/ret
$ /tmp/ret; echo "exit $?"
exit 42
```

### Lexing

Before we can turn the above text into machine code, we need to define what the possible elements of the text are, that is, its data structure. We will define this in a module `src/ir.rs`, starting with only what we need: an `i64` type, a `ret` instruction, a block structure, and a function structure.

```rust
pub enum Ty {
    I64,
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

pub struct Module {
    pub funcs: Vec<Function>,
}

impl Module {
    pub fn get(&self, name: &str) -> Option<&Function> {
        self.funcs.iter().find(|f| f.name == name)
    }
}
```

Modules are the top level container of all other objects. Each module contains a list of functions; each function contains a list of blocks, the first of which is the entry block; each block contains a list of instructions, the last of which is the terminator.

Parsing happens in two steps. The **lexer** turns characters into tokens, the **parser** turns tokens into the data structure. For our program the lexer needs to know about four kinds of token:

- words: `define`, `i64`, `ret`, `entry`. Keywords, types, opcodes and block labels are all just words, which are told apart by position.
- global names: `@main`. These are identifiers that start with `@`.
- integers: `42`. Anything that fits in 64 bits is accepted, signed or unsigned, so `-1` and `18446744073709551615` are two spellings of the same bits.
- punctuation: `() {} :`.

Whitespace is skipped, and `;` starts a comment that runs to the end of the line. Given this, we can start writing our lexer in a module `src/lex.rs`.

```rust
enum Tok {
    Word(String),
    Global(String),
    Int(i64),
    Punct(char),
    Eof,
}

impl fmt::Display for Tok {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tok::Word(w) => write!(f, "`{w}`"),
            Tok::Global(n) => write!(f, "`@{n}`"),
            Tok::Int(n) => write!(f, "`{n}`"),
            Tok::Punct(c) => write!(f, "`{c}`"),
            Tok::Eof => write!(f, "end of file"),
        }
    }
}

pub struct Pos {
    pub line: u32,
    pub col: u32,
}

pub struct ParseError {
    pub pos: Pos,
    pub msg: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}: {}", self.pos.line, self.pos.col, self.msg)
    }
}

type PResult<T> = Result<T, ParseError>;

fn lex(src: &str) -> PResult<Vec<(Tok, Pos)>> {
    let mut toks = Vec::new();
    let mut eof = Pos { line: 1, col: 1 };

    for (line, text) in (1..).zip(src.split('\n')) {
        let chars: Vec<char> = text.chars().collect();
        toks.extend(lex_line(line, &chars)?);
        eof = Pos { line, col: chars.len() as u32 + 1 };
    }
    toks.push((Tok::Eof, eof));
  
    Ok(toks)
}
```

The lexer reads the source line by line, collects the tokens, and pushes them into a vector, completed by an `Eof` token. Each token is stored alongside its position, so it can be reported in case of an error.

Lines are lexed with a loop over the characters, stopping at the end of the line or the comment mark. Characters are then lexed word by word.

```rust
fn lex_line(line: u32, chars: &[char]) -> PResult<Vec<(Tok, Pos)>> {
    let mut toks = Vec::new();
    let mut i = 0;
    while i < chars.len() && chars[i] != ';' {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        let col = i as u32 + 1;
        let (tok, len) = lex_word(&chars[i..]).map_err(|msg| ParseError { pos: Pos { line, col }, msg })?;
        toks.push((tok, Pos { line, col }));
        i += len;
    }
    Ok(toks)
}
```

For each word, the first character is matched to determine what kind of token it is. The rest of the word is then read according to the rules for that token.

```rust
fn lex_word(word: &[char]) -> Result<(Tok, usize), String> {
    let c = word[0];
    let text = |len: usize| -> String { word[..len].iter().collect() };
    match c {
        '@' => match span(&word[1..], is_ident_char) {
            0 => Err(format!("expected a name after `@`")),
            n => Ok((Tok::Global(word[1..=n].iter().collect()), n + 1)),
        },
        '0'..='9' | '-' if c != '-' || word.get(1).is_some_and(char::is_ascii_digit) => {
            let len = 1 + span(&word[1..], |c| c.is_ascii_digit());
            Ok((Tok::Int(parse_int(&text(len))?), len))
        }
        c if c.is_ascii_alphabetic() || c == '_' => {
            let len = span(word, is_ident_char);
            Ok((Tok::Word(text(len)), len))
        }
        '(' | ')' | '{' | '}' | ':' => Ok((Tok::Punct(c), 1)),
        _ => Err(format!("unexpected character `{c}`")),
    }
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '$' | '-')
}

fn parse_int(text: &str) -> Result<i64, String> {
    text.parse::<i128>()
        .ok()
        .filter(|n| (i64::MIN as i128..=u64::MAX as i128).contains(n))
        .map(|n| n as i64)
        .ok_or_else(|| format!("integer `{text}` does not fit in 64 bits"))
}

fn span(chars: &[char], ok: fn(char) -> bool) -> usize {
    chars.iter().take_while(|&&c| ok(c)).count()
}
```

### Parsing

The result of the lexing phase is a list of tokens. These tokens interact with each other according to some rules, which form the grammar of our language:

```
module       :=  function*
function     :=  'define' type @name '(' ')' '{' block+ '}'
block        :=  label ':' instruction* terminator
instruction  :=  'ret' type integer
```

A module is a list of functions. A function starts with the keyword `define`, followed by a type, and so on. Since each level depends on the level immediately below it, we can implement the parser as a recursive descent from the top level (the module) down to the lowest level (the instructions). We will start with the definition of a `Parser` and the top-level `parse_module` function:

```rust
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

    fn pos(&self) -> Pos {
        self.toks[self.at].1
    }
}
```

A parser object is first created, holding a list of tokens from the lexer and a cursor pointing at the first item. It then advances through the tokens, parsing functions one by one until it reaches the end of the file. This makes the first level of the grammar.

The second level, the function, is parsed by first looking for the `define` keyword, then the return type, followed by a global identifier, and a `()` pair. After the first `{` starts the body of the function, itself a list of blocks. This makes the second level.

```rust
impl Parser {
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

    fn expect_global(&mut self) -> PResult<String> {
        match self.peek().clone() {
            Tok::Global(n) => {
                self.at += 1;
                Ok(n)
            }
            t => self.error(format!("expected a function name like `@f`, found {t}")),
        }
    }

    fn expect_word(&mut self, w: &str) -> PResult<()> {
        if self.eat_word(w) {
            Ok(())
        } else {
            self.error(format!("expected `{w}`, found {}", self.peek()))
        }
    }

    fn eat_word(&mut self, w: &str) -> bool {
        if matches!(self.peek(), Tok::Word(x) if x == w) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn error<T>(&self, msg: String) -> PResult<T> {
        Err(ParseError { pos: self.pos(), msg })
    }
}
```

Blocks are comprised of a label, followed by `:`, a list of instructions, and a terminator. This makes the third level.

```rust
impl Parser {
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

    fn peek_at(&self, k: usize) -> &Tok {
        &self.toks[(self.at + k).min(self.toks.len() - 1)].0
    }
}
```

Finally, instructions are matched against their opcode and their expected arguments. This makes the fourth and final level.

```rust
impl Parser {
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

    fn next(&mut self) -> Tok {
        let t = self.toks[self.at].0.clone();
        if t != Tok::Eof {
            self.at += 1;
        }
        t
    }
}
```

LLVM IR is easy to parse by design. A few checks are already performed, such as making sure that the return type of a `ret` instruction matches the function's return type, and that blocks and functions are not defined twice. With the parser in place, we can now read the program and turn it into a `Module` data structure; for now, we will just parse and print back the parsed structure. We will need a few `Display` impls for this. In `src/ir.rs`:

```rust
impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Ty::I64 => "i64",
        })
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
```

Finally, in `src/main.rs`, we actually read the file, parse it, and print it back:

```rust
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
```

Running this on our example program, we get exactly the same text back. Furthermore, running it on a "bad" version of the program, where the return type is `i32` instead of `i64`, produces a nice error message:

```bash
$ cargo run -q -- fmt examples/ret.ll

define i64 @main() {
entry:
  ret i64 42
}

$ printf 'define i64 @main() {\nentry:\n  ret i32 42\n}\n' > /tmp/bad.ll
$ cargo run -q -- fmt /tmp/bad.ll

/tmp/bad.ll:3:7: unknown type `i32` (kiln knows i64)
```