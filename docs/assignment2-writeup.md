# Assignment 2 — Better Diagnostics

## Changes

`diagnostics.rs` defines the diagnostic: a severity, a headline, a primary
source label, secondary labels, and optional help. `typecheck.rs` uses those
labels to point back to a variable declaration or the enclosing function.
Return mismatches underline the returned expressions and show the expected type.

The renderer prints filenames, line numbers, source text, and underlines. Source
spans remain byte ranges; rendering converts positions into terminal columns.
Tabs expand at four-column stops, and `unicode-width` estimates Unicode display
width. ANSI headline colours are enabled when stdout is a terminal.

`parser.rs` leaves the delimiter in place when an expression fails at a known
boundary. Its `ExpressionKind::Error` placeholder lets the enclosing statement
survive. For example, `x: int = ;` still declares `x`, so later uses of `x`
resolve. If the parser cannot complete the statement, it skips to a statement
boundary and inserts `StatementKind::Error` instead.

The type checker collects errors across statements and functions. Conditions
and branch bodies are checked independently. The driver in `compile.rs` runs
semantic checks on recovered trees when name resolution succeeds, combines
syntax and type error counts, and stops before code generation if either fails.

## Evaluation

Ten broken programs cover multiple syntax errors, type mismatches, nested and
top-level recovery, invalid characters, integer overflow, unexpected EOF, and
display alignment. The comparison uses a separate checkout of `dtk1/Assignment-1`
at revision `d5be67446d7bcddf755827c63c38c33f48d87c52`. Both compilers ran the
same inputs with `--validate`; the output is in [`compaison_assign1.md`](../compaison_assign1.md).

All ten checks returned the expected error counts and nonzero exit codes. The
baseline stopped at the first error in nine cases and panicked on
`broken-lexical.eta`. In `broken-mixed.eta`, the parser recovers after `x: int = ;`,
so the type checker still catches `flag: bool = 7`. In `broken-assignment.eta`,
the diagnostic points to both `x = true` and the earlier `x: int` declaration.
The tab-indented Unicode case shows four carets beneath `"界"`.

Three valid programs passed semantic validation, compilation, and execution,
returning 18 for arithmetic precedence, 10 for the `for` loop, and 1 for a
false-condition `do/while`. A regression test checks that malformed initializers
preserve their declarations and that the type checker still reports a later
type error.

## Lessons and Limitations

If `expect()` consumes an unexpected `}`, recovery can skip statements after
the block. Leaving the token in place lets the block parser close the block
normally. Rendering has a similar boundary problem: a byte offset locates the
text, but we have to measure display columns to put the caret under it.

If the parser cannot finish a declaration, statement recovery can still discard
it. Name resolution also stops at its first error. Return labels point to the
function name, and some array diagnostics label the same range twice.
