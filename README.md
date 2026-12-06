# Assignment 2 — Better Diagnostics

**Course:** Formal Languages & Compilers — University of Trento  
**Authors:** Daulet Tlegenov and Othman Ouledbyi

An extension of the Assignment 1 Eta compiler that reports multiple errors in a
single run and shows where they occur. The workspace contains the compiler
(`rwetac`) and a WebAssembly execution harness (`runtime`). Assignment 1's `for`
and `do/while` desugaring remains supported.

## Features

- Structured diagnostics with severity, a headline, primary and secondary source
  labels, and optional help. Headlines use ANSI colours when stdout is a terminal.
- Source excerpts with filenames, line numbers, and underlines. Byte-based spans
  are rendered using Unicode display widths and four-column tab stops.
- Parser recovery within blocks and between top-level declarations, with brace
  depth tracking and `StatementKind::Error` placeholders for malformed statements.
- Invalid-token diagnostics and integer-literal overflow handling without panics
  in the supplied lexical stress test.
- Type-error collection across statements and functions, including branch and
  loop bodies whose conditions are invalid.
- Secondary labels for variable declarations and function return contexts.
- Semantic checking of recovered ASTs when name resolution succeeds, with code
  generation blocked whenever errors have been reported.

## Requirements

- Stable Rust and Cargo via [rustup](https://rustup.rs/). The workspace uses
  Edition 2024 and selects `stable` in `rust-toolchain.toml`.
- Python 3 for the diagnostic-check and comparison scripts.
- Git and network access to download the pinned baseline for the comparison.

## Build and Run

From the repository root:

```bash
cargo build --workspace
```

Validate an Eta program without generating WebAssembly:

```bash
cargo run --bin rwetac -- --validate valid-expression.eta
```

Compile and execute it:

```bash
cargo run --bin rwetac -- valid-expression.eta
cargo run --bin runtime -- valid-expression.wat
```

The compiler writes a `.wat` file beside the input. The runtime's `Result` line
contains the returned values.

| Valid fixture | Expected runtime result |
|---|---|
| `valid-expression.eta` | `Result : [I64(18)]` |
| `valid-for.eta` | `Result : [I64(10)]` |
| `valid-do-while.eta` | `Result : [I64(1)]` |

All three fixtures have passed validation, compilation, and execution locally.

## Diagnostic Stress Tests

```bash
python scripts/check_diagnostics.py
```

Use `python3` if that is your Python command. The runner checks each fixture's
diagnostic count and nonzero exit status, imposes a 30-second timeout per case,
and saves output to `diagnostics-after.txt`. Broken inputs are expected to fail
compilation; the runner itself succeeds when all checks pass.

| Fixture | Expected diagnostics | Coverage |
|---|---:|---|
| `broken-parser.eta` | 2 | Multiple malformed statements |
| `broken-types.eta` | 3 | Type errors across functions |
| `broken-conditions.eta` | 5 | Invalid conditions and branch/body errors |
| `broken-mixed.eta` | 2 | Syntax and type errors in one file |
| `broken-assignment.eta` | 1 | Assignment and declaration labels |
| `broken-top-level.eta` | 2 | Recovery between declarations |
| `broken-lexical.eta` | 3 | Invalid character, overflow, and a later type error |
| `broken-alignment.eta` | 1 | Tabs and wide Unicode text |
| `broken-eof.eta` | 2 | Missing initializer and closing brace |
| `broken-nested.eta` | 2 | Nested-block recovery |

**Latest verified result: 10/10 cases passed.** Counts are smoke checks; the saved
output also needs inspection for useful recovery, accurate labels, and alignment.

## Before-and-After Comparison

```bash
python scripts/compare_diagnostics.py
```

This builds the current compiler and a temporary checkout of
[`dtk1/Assignment-1`](https://github.com/dtk1/Assignment-1) at revision
`d5be67446d7bcddf755827c63c38c33f48d87c52`. It runs the same ten inputs through both
versions with `--validate` and writes the inputs, exit statuses, and captured
output to `diagnostics-comparison.md`.

The captured baseline stops at its first error in nine cases and panics on the
lexical fixture. The current compiler reports the expected diagnostics in all
ten cases without timeouts or panics.

## Compiler Tests

```bash
cargo check -p rwetac
cargo test -p rwetac --test file_tests
cargo test -p rwetac --test record_typecheck
INSTA_UPDATE=no cargo test -p rwetac
```

The last command uses Git Bash syntax and disables snapshot updates during the
full-suite check. Review differences against their source fixtures before
changing expected snapshots.

### Current verification status

- `cargo check -p rwetac`: passed.
- `file_tests`: 3 passed, 0 failed, after updating recovery-aware helpers and
  reviewing eight changed snapshots.
- `record_typecheck`: 6 passed, 0 failed, after reviewing four inline snapshots.
- `typecheck_test`: 28 passed, 0 failed, after updating shared helpers to check
  collected errors and reviewing the inline snapshot changes.
- Full compiler suite with snapshot updates disabled: **76 passed, 0 failed**;
  2 doctests ignored.

## Project Layout

```text
rwetac/                       Eta compiler and compiler tests
  src/diagnostics.rs          Diagnostic model and terminal renderer
  src/lexer.rs                Token stream and automatic semicolon insertion
  src/parser.rs               Parsing, recovery, and parser diagnostics
  src/typecheck.rs            Type checking and structured type diagnostics
  src/compile.rs              Compilation driver and error reporting
runtime/                      WebAssembly execution harness and tests
scripts/check_diagnostics.py  Ten-case diagnostic smoke checks
scripts/compare_diagnostics.py  Pinned baseline comparison
broken-*.eta                  Diagnostic stress-test inputs
valid-*.eta                   Valid expression and loop regression inputs
diagnostics-after.txt         Captured diagnostic-check results
diagnostics-comparison.md     Actual before-and-after output
docs/assignment2-writeup.md   Design, evaluation, and limitations
examples/                    Inherited Assignment 1 loop examples
run_examples.sh              Runner for the six inherited examples
```

## Limitations

Recovery may discard malformed statements and their declarations. Name resolution
stops at its first error, which can prevent type checking of a recovered tree.
Individual expressions may stop at their first internal failure. Return-context
labels identify the function name rather than the return-type annotation.
Parameter and array/record-target declaration labels need further location
tracking. Unicode widths are terminal-display estimates, and more malformed
nesting cases need testing. Some array diagnostics have redundant primary and
secondary labels covering the same source range.
