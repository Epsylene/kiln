# Kiln

Kiln is a small compiler that reads textual LLVM IR (`.ll`) and emits x86-64 assembly. It is written in Rust with no dependencies, as a learning project.

## Usage

You need a Rust toolchain (edition 2024), and `cc` on x86-64 Linux to assemble and link the output.

```bash
cargo run -- fmt examples/arith.ll                  # parse and print the IR back
cargo run -- asm examples/arith.ll                  # print x86-64 assembly
cargo run -- build examples/arith.ll -o /tmp/arith  # compile and link an executable
```

`build` also writes the assembly next to the executable (here, `/tmp/arith.s`). Without `-o`, the executable is placed next to the input file.

## Example

`examples/arith.ll` computes 42 and returns it from `main`, which makes it the exit code:

```llvm
define i64 @main() {
entry:
  %a = add i64 3, 4
  %b = mul i64 %a, 6
  %c = sub i64 %b, %a
  %d = add i64 %c, %a
  ret i64 %d
}
```

```console
$ /tmp/arith; echo "exit $?"
exit 42
```

## Supported IR

Kiln handles a small subset of LLVM IR for now:

- functions without parameters
- the `i64` type
- `add`, `sub`, `mul` and `ret`

There are no calls, branches or memory operations yet.

## How it works

| File | Role |
| --- | --- |
| `src/lex.rs` | Splits the source text into tokens |
| `src/parse.rs` | Builds the IR from the tokens, checking names and types |
| `src/ir.rs` | Defines the IR: modules, functions, blocks, instructions, values |
| `src/display.rs` | Prints the IR back as text |
| `src/x86.rs` | Lowers the IR to x86-64 instructions |
| `src/asm.rs` | Writes those instructions as Intel-syntax assembly |

There is no register allocation yet: each computed value gets its own stack slot, and is loaded into a register when used.
