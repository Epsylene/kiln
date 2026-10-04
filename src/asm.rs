use std::fmt;

const INDENT: &str = "    ";
const MNEMONIC_WIDTH: usize = 7;

#[derive(Default)]
pub struct Asm {
    out: String,
}

impl Asm {
    pub fn new() -> Asm {
        Asm::default()
    }

    pub fn line(&mut self, args: fmt::Arguments) {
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

    pub fn finish(self) -> String {
        self.out
    }
}

macro_rules! emit {
    ($asm:expr, $($fmt:tt)*) => {
        $asm.line(format_args!($($fmt)*))
    };
}

pub(crate) use emit;
