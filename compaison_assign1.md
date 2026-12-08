# Diagnostic output comparison

Baseline repository: https://github.com/dtk1/Assignment-1.git

Baseline revision: `d5be67446d7bcddf755827c63c38c33f48d87c52`

Both versions were run with `--validate`.

## broken-parser.eta

### Input

```eta
main(): int {
    x: int = ;
    y: int = ;
    return 0
}

```

### Before

Exit status `1`

```text
Error: Parsing failed at 2:14. Unexpected Token Semicolon! Message: Primary Expression not possible!


```

### After

Exit status `1`

```text
error: parsing failed
 --> broken-parser.eta:2:14
  |
2 |     x: int = ;
  |              ^ Unexpected Token Semicolon! Message: Expected expression
error: parsing failed
 --> broken-parser.eta:3:14
  |
3 |     y: int = ;
  |              ^ Unexpected Token Semicolon! Message: Expected expression
Error: compilation stopped after 2 error(s)

```

## broken-types.eta

### Input

```eta
main(): int {
    x: int = true
    flag: bool = 7
    return 0
}

other(): bool {
    return 1
}

```

### Before

Exit status `1`

```text
Error: Typechecking failed: Type Error at 2:14.  Initializer has wrong type. Found bool

```

### After

Exit status `1`

```text
error: type checking failed
 --> broken-types.eta:2:14
  |
2 |     x: int = true
  |              ^^^^ Initializer has wrong type. Found bool. Expected int
 --> broken-types.eta:2:5
  |
2 |     x: int = true
  |     ------ variable declared here with type int
help: Provide values compatible with the expected type int.
error: type checking failed
 --> broken-types.eta:3:18
  |
3 |     flag: bool = 7
  |                  ^ Initializer has wrong type. Found int. Expected bool
 --> broken-types.eta:3:5
  |
3 |     flag: bool = 7
  |     ---------- variable declared here with type bool
help: Provide values compatible with the expected type bool.
error: type checking failed
 --> broken-types.eta:8:12
  |
8 |     return 1
  |            ^ Return values have type (int). Expected (bool)
 --> broken-types.eta:7:1
  |
7 | other(): bool {
  | ----- function declared here with return type (bool)
help: Provide values compatible with the expected type (bool).
Error: compilation stopped after 3 error(s)

```

## broken-conditions.eta

### Input

```eta
main(): int {
    if 1 {
        a: int = true
    } else {
        b: bool = 7
    }

    while 2 {
        c: int = false
    }

    return 0
}

```

### Before

Exit status `1`

```text
Error: Typechecking failed: Type Error at 2:8.  Guard of If has to have Type bool. Found int

```

### After

Exit status `1`

```text
error: type checking failed
 --> broken-conditions.eta:2:8
  |
2 |     if 1 {
  |        ^ Condition of if has type int. Expected bool
help: Provide values compatible with the expected type bool.
error: type checking failed
 --> broken-conditions.eta:3:18
  |
3 |         a: int = true
  |                  ^^^^ Initializer has wrong type. Found bool. Expected int
 --> broken-conditions.eta:3:9
  |
3 |         a: int = true
  |         ------ variable declared here with type int
help: Provide values compatible with the expected type int.
error: type checking failed
 --> broken-conditions.eta:5:19
  |
5 |         b: bool = 7
  |                   ^ Initializer has wrong type. Found int. Expected bool
 --> broken-conditions.eta:5:9
  |
5 |         b: bool = 7
  |         ------- variable declared here with type bool
help: Provide values compatible with the expected type bool.
error: type checking failed
 --> broken-conditions.eta:8:11
  |
8 |     while 2 {
  |           ^ Condition of while has type int. Expected bool
help: Provide values compatible with the expected type bool.
error: type checking failed
 --> broken-conditions.eta:9:18
  |
9 |         c: int = false
  |                  ^^^^^ Initializer has wrong type. Found bool. Expected int
 --> broken-conditions.eta:9:9
  |
9 |         c: int = false
  |         ------ variable declared here with type int
help: Provide values compatible with the expected type int.
Error: compilation stopped after 5 error(s)

```

## broken-mixed.eta

### Input

```eta
main(): int {
    x: int = ;
    flag: bool = 7
    return 0
}

```

### Before

Exit status `1`

```text
Error: Parsing failed at 2:14. Unexpected Token Semicolon! Message: Primary Expression not possible!


```

### After

Exit status `1`

```text
error: parsing failed
 --> broken-mixed.eta:2:14
  |
2 |     x: int = ;
  |              ^ Unexpected Token Semicolon! Message: Expected expression
error: type checking failed
 --> broken-mixed.eta:3:18
  |
3 |     flag: bool = 7
  |                  ^ Initializer has wrong type. Found int. Expected bool
 --> broken-mixed.eta:3:5
  |
3 |     flag: bool = 7
  |     ---------- variable declared here with type bool
help: Provide values compatible with the expected type bool.
Error: compilation stopped after 2 error(s)

```

## broken-assignment.eta

### Input

```eta
main(): int {
    x: int = 0
    x = true
    return 0
}

```

### Before

Exit status `1`

```text
Error: Typechecking failed: Type Error at 3:5.  Types of LHS and RHS are mismatched. LHS: [Int] RHS: [Bool]

```

### After

Exit status `1`

```text
error: type checking failed
 --> broken-assignment.eta:3:5
  |
3 |     x = true
  |     ^^^^^^^^ Types of LHS and RHS are mismatched. LHS: [Int] RHS: [Bool]
 --> broken-assignment.eta:2:5
  |
2 |     x: int = 0
  |     ------ variable declared here with type int
Error: compilation stopped after 1 error(s)

```

## broken-top-level.eta

### Input

```eta
bad: int = ;

main(): int {
    flag: bool = 7
    return 0
}

```

### Before

Exit status `1`

```text
Error: Parsing failed at 1:12. Unexpected Token Semicolon! Message: Primary Expression not possible!


```

### After

Exit status `1`

```text
error: parsing failed
 --> broken-top-level.eta:1:12
  |
1 | bad: int = ;
  |            ^ Unexpected Token Semicolon! Message: Expected expression
error: type checking failed
 --> broken-top-level.eta:4:18
  |
4 |     flag: bool = 7
  |                  ^ Initializer has wrong type. Found int. Expected bool
 --> broken-top-level.eta:4:5
  |
4 |     flag: bool = 7
  |     ---------- variable declared here with type bool
help: Provide values compatible with the expected type bool.
Error: compilation stopped after 2 error(s)

```

## broken-lexical.eta

### Input

```eta
main(): int {
    x: int = @;
    y: int = 999999999999999999999999999999;
    flag: bool = 7
    return 0
}

```

### Before

Exit status `101`

```text

thread 'main' (16872) panicked at rwetac\src\parser.rs:120:21:
Consume called on EOF
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

```

### After

Exit status `1`

```text
error: lexical error
 --> broken-lexical.eta:2:14
  |
2 |     x: int = @;
  |              ^ Invalid token "@"
error: lexical error
 --> broken-lexical.eta:3:14
  |
3 |     y: int = 999999999999999999999999999999;
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Invalid token "999999999999999999999999999999"
error: type checking failed
 --> broken-lexical.eta:4:18
  |
4 |     flag: bool = 7
  |                  ^ Initializer has wrong type. Found int. Expected bool
 --> broken-lexical.eta:4:5
  |
4 |     flag: bool = 7
  |     ---------- variable declared here with type bool
help: Provide values compatible with the expected type bool.
Error: compilation stopped after 3 error(s)

```

## broken-alignment.eta

### Input

```eta
main(): int {
	x: int = "界"
	return 0
}

```

### Before

Exit status `1`

```text
Error: Typechecking failed: Type Error at 2:11.  Initializer has wrong type. Found int[]

```

### After

Exit status `1`

```text
error: type checking failed
 --> broken-alignment.eta:2:14
  |
2 |     x: int = "界"
  |              ^^^^ Initializer has wrong type. Found int[]. Expected int
 --> broken-alignment.eta:2:5
  |
2 |     x: int = "界"
  |     ------ variable declared here with type int
help: Provide values compatible with the expected type int.
Error: compilation stopped after 1 error(s)

```

## broken-eof.eta

### Input

```eta
main(): int {
    x: int = ;
    return 0

```

### Before

Exit status `1`

```text
Error: Parsing failed at 2:14. Unexpected Token Semicolon! Message: Primary Expression not possible!


```

### After

Exit status `1`

```text
error: parsing failed
 --> broken-eof.eta:2:14
  |
2 |     x: int = ;
  |              ^ Unexpected Token Semicolon! Message: Expected expression
error: parsing failed
 --> broken-eof.eta:4:1
  |
4 | 
  | ^ Unexpected Token Eof! Message: Expected RBrace
Error: compilation stopped after 2 error(s)

```

## broken-nested.eta

### Input

```eta
main(): int {
    if true {
        x: int = ;
    }

    flag: bool = 7
    return 0
}

```

### Before

Exit status `1`

```text
Error: Parsing failed at 3:18. Unexpected Token Semicolon! Message: Primary Expression not possible!


```

### After

Exit status `1`

```text
error: parsing failed
 --> broken-nested.eta:3:18
  |
3 |         x: int = ;
  |                  ^ Unexpected Token Semicolon! Message: Expected expression
error: type checking failed
 --> broken-nested.eta:6:18
  |
6 |     flag: bool = 7
  |                  ^ Initializer has wrong type. Found int. Expected bool
 --> broken-nested.eta:6:5
  |
6 |     flag: bool = 7
  |     ---------- variable declared here with type bool
help: Provide values compatible with the expected type bool.
Error: compilation stopped after 2 error(s)

```

