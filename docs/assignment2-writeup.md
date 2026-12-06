# Assignment 2 — Better Diagnostics

## Changes

Diagnostics now contain a severity, headline, primary labelled span, secondary
labelled spans, and optional help. This representation is separate from terminal
rendering. Type errors can point back to a variable declaration or the enclosing
function's name. Return mismatches highlight returned expressions and include
help describing the expected type.

The renderer prints filenames, line numbers, source text, and underlines. Source
spans remain byte ranges; rendering converts positions into terminal columns.
Tabs expand at four-column stops, and `unicode-width` estimates Unicode display
width. ANSI headline colours are enabled when stdout is a terminal.

Parser recovery records errors and resumes at statement separators, closing
braces, or recognizable top-level declarations. Malformed statements become
`StatementKind::Error` placeholders. Token consumption tracks brace depth so
synchronization distinguishes nested blocks from file scope. Invalid tokens
retain their text and span, while overflowing integer literals produce
diagnostics instead of panics.

The type checker collects errors across statements and functions. Conditions
and branch bodies are checked independently. The driver allows recovered trees
to reach semantic analysis when resolution succeeds, combines syntax and type
error counts, and prevents code generation after any reported error.

## Evaluation

Ten broken programs cover multiple syntax errors, type mismatches, nested and
top-level recovery, invalid characters, integer overflow, unexpected EOF, and
display alignment. The baseline is Assignment 1 revision
`d5be67446d7bcddf755827c63c38c33f48d87c52`, an ancestor of the local implementation.
Both compilers ran the same inputs with `--validate`; actual transcripts are
saved in `diagnostics-comparison.md`.

All 10 smoke checks passed with expected counts and unsuccessful
exit codes. The baseline stopped at its first error in nine cases and panicked
on the lexical fixture. The current compiler reported both lexical errors and
the later type mismatch without panicking. The assignment fixture
labels the integer declaration behind an invalid boolean assignment. The
tab-indented Unicode fixture displays four carets beneath `"界"`, and the
missing-brace fixture shows an EOF caret at line 4, column 1.

`cargo check -p rwetac` passed. Three valid programs passed semantic validation,
compilation, and execution, returning 18 for arithmetic precedence, 10 for the
`for` loop, and 1 for a false-condition `do/while`. After updating helpers to
inspect collected errors and reviewing snapshot changes, the full compiler
suite passed with snapshot updates disabled: 76 tests passed, none failed, and
two doctests were ignored. The typechecker target passed all 28 tests.

## Lessons and Limitations

Recovery must preserve boundaries: consuming an unexpected closing brace can
make synchronization skip subsequent statements. Peeking before consuming and
tracking brace depth avoids losing that boundary in the tested cases. Byte
offsets also differ from display columns: UTF-8 characters occupy variable byte
counts, wide characters occupy multiple columns, and tabs depend on position.

Recovery can discard declarations, and name resolution still stops at its first
error. Expressions may stop at their first internal failure. Return labels use
function-name spans. Some array diagnostics redundantly label the same range as
both primary and secondary. Count checks alone cannot prove diagnostic correctness or
all recovery paths; malformed nesting and broader regression coverage still
need testing.
