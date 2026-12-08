use std::{fs, path::Path};

use rwetac::ast::{Declaration, ExpressionKind, StatementKind};
use rwetac::{lexer, parser, resolver, typecheck};

fn run_invalid_case(src: &str) -> String {
    let lexer = lexer::Lexer::new(src);
    let mut parser = parser::Parser::new(lexer);

    let result = parser.parse_program();
    let mut errors = parser.take_errors();

    if let Err(error) = result {
        errors.push(error);
    }

    assert!(
        !errors.is_empty(),
        "Invalid parser fixture produced no errors"
    );

    errors
        .into_iter()
        .map(|error| format!("Failure: {error}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn run_invalid_case_type(src: &str) -> String {
    let lexer = lexer::Lexer::new(src);
    let mut parser = parser::Parser::new(lexer);

    let result = parser.parse_program();
    let parse_errors = parser.take_errors();

    assert!(
        parse_errors.is_empty(),
        "Semantic fixture contains syntax errors: {parse_errors:?}"
    );

    let mut ast = result.expect("Semantic fixture failed to parse");
    let mut resolver = resolver::Resolver::new();

    if let Err(error) = resolver.resolve(&mut ast) {
        return format!("Failure: {}", error.msg);
    }

    let mut tchecker = typecheck::Typechecker::new();
    let errors = tchecker.typecheck_all(&ast);

    assert!(
        !errors.is_empty(),
        "Invalid semantic fixture produced no errors"
    );

    errors
        .into_iter()
        .map(|error| format!("Failure: {error}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn malformed_expressions_preserve_declarations_and_later_errors() {
    let src = "\
main(): int {
    x: int = ;
    x = ;
    y: int = (1 + );
    flag: bool = 7
    return x + y
}";
    let mut parser = parser::Parser::new(lexer::Lexer::new(src));
    let mut program = parser.parse().unwrap();
    assert_eq!(parser.take_errors().len(), 3);

    let Declaration::FunDecl(main) = &program.decls[0] else {
        panic!("Expected a function declaration");
    };
    for index in [0, 2] {
        let StatementKind::LocalDecl(variable) = &main.body.stmts[index].kind else {
            panic!("Expected a local variable declaration");
        };
        assert!(matches!(
            variable.init.as_ref().unwrap().kind,
            ExpressionKind::Error
        ));
    }

    resolver::Resolver::new().resolve(&mut program).unwrap();
    let errors = typecheck::Typechecker::new().typecheck_all(&program);
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].to_string(),
        "Initializer has wrong type. Found int. Expected bool"
    );
}

#[test]
fn invalid_input_reports_type_errors_instead_of_crashing() {
    let cases = [
        (
            "main(): int { x: int = 1; return x(); }\n",
            "Cannot call a value of type int",
        ),
        (
            "main(): int { x: int = 1; x(); return 0; }\n",
            "Cannot call a value of type int",
        ),
        (
            "main(p: Missing): int { return p.x; }\n",
            "Unknown record type Missing",
        ),
        (
            "main(): int { p: Missing; return 0; }\n",
            "Unknown record type Missing",
        ),
        (
            "f(): int { return 1; }\nmain(): int { return f; }\n",
            "f must be called to be used as a value",
        ),
        (
            "n: int = 1 + 2;\nmain(): int { return n; }\n",
            "A global initializer must be an integer or boolean literal",
        ),
        (
            "a: int[2];\nmain(): int { return length(a); }\n",
            "Global arrays cannot specify dimensions; assign an array inside a function",
        ),
    ];

    for (source, expected) in cases {
        assert_eq!(
            run_invalid_case_type(source),
            format!("Failure: {expected}"),
            "{source}"
        );
    }
}

#[test]
fn invalid_parse_cases() {
    let dir = Path::new("tests/inputs/invalid");
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let src = fs::read_to_string(path).unwrap();
        let out = run_invalid_case(&src);
        // let snapshot_name = format!("invalid_parse_case_{}", name);
        insta::with_settings!({
            snapshot_suffix => name
        },
        {
            insta::assert_snapshot!(out);
        }
        );
    }
    // panic!("b")
}

#[test]
fn invalid_typecheck_cases() {
    let dir = Path::new("tests/inputs/invalid_semantic");
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let src = fs::read_to_string(path).unwrap();
        let out = run_invalid_case_type(&src);
        // let snapshot_name = format!("invalid_parse_case_{}", name);
        insta::with_settings!({
            snapshot_suffix => name
        },
        {
            insta::assert_snapshot!(out);
        }
        );
    }
    // panic!("b")
}

#[test]
fn valid_cases() {
    let dir = Path::new("tests/inputs/");
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            continue;
        }
        if path.extension().unwrap() != "eta" {
            continue;
        }
        println!("{:?}", path);
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let wat_path = path.with_extension("wat");
        // Both settings: the optimizer has emitted invalid WASM before, and
        // checking only the unoptimized build is what hid it.
        for opt in [false, true] {
            let pipeline = opt.then(rwetac::setting::Pipeline::default_full);
            if let Err(e) = rwetac::compile::compile(
                rwetac::setting::Stage::Codegen,
                false,
                pipeline,
                false,
                None,
                &path,
            ) {
                panic!("{name} (opt={opt}): compilation failed: {e:?}");
            }
            let wat_code = fs::read_to_string(&wat_path).unwrap();
            fs::remove_file(&wat_path).unwrap();
            // Asserted, not snapshotted: a snapshot of a fixed success string lets
            // `cargo insta accept` bless a validation failure as the expectation.
            if let Err(e) = wat::parse_str(&wat_code) {
                panic!("{name} (opt={opt}): generated wat failed to validate: {e:#?}");
            }
        }
    }
}
