use std::fmt;

#[derive(Clone, Copy)]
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

pub type PResult<T> = Result<T, ParseError>;

#[derive(Clone, PartialEq, Eq)]
pub enum Tok {
    Word(String),
    Local(String),
    Global(String),
    Int(i64),
    Punct(char),
    Eof,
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

pub fn lex(src: &str) -> PResult<Vec<(Tok, Pos)>> {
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

fn lex_word(word: &[char]) -> Result<(Tok, usize), String> {
    let c = word[0];
    let text = |len: usize| -> String { word[..len].iter().collect() };
    
    match c {
        '%' | '@' => match span(&word[1..], is_ident_char) {
            0 => Err(format!("expected a name after `{c}`")),
            n => {
                let name: String = word[1..=n].iter().collect();
                let tok = if c == '%' { Tok::Local(name) } else { Tok::Global(name) };
                Ok((tok, n + 1))
            },
        },
        '0'..='9' | '-' if c != '-' || word.get(1).is_some_and(char::is_ascii_digit) => {
            let len = 1 + span(&word[1..], |c| c.is_ascii_digit());
            Ok((Tok::Int(parse_int(&text(len))?), len))
        }
        c if c.is_ascii_alphabetic() || c == '_' => {
            let len = span(word, is_ident_char);
            Ok((Tok::Word(text(len)), len))
        }
        '(' | ')' | '{' | '}' | ',' | '=' | ':' => Ok((Tok::Punct(c), 1)),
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
