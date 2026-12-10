use lisp_interpreter::evaluator::{evaluate, ExprError};
use lisp_interpreter::parser::{parse, Expr, ParseError};
use lisp_interpreter::tokenizer::{tokenize, Token};

const OPS: [char; 4] = ['+', '-', '*', '/'];

#[derive(Debug, PartialEq)]
enum RunError {
    Parse(ParseError),
    Eval(ExprError),
}

fn run(src: &str) -> Result<f64, RunError> {
    let tokens = tokenize(src);
    let expr = parse(&tokens).map_err(RunError::Parse)?;
    evaluate(&expr).map_err(RunError::Eval)
}

fn ok(src: &str) -> f64 {
    run(src).unwrap_or_else(|e| panic!("{src:?} should pass, got {e:?}"))
}

fn parse_src(src: &str) -> Result<Expr, ParseError> {
    parse(&tokenize(src))
}

fn lisp_apply(op: char, args: &[f64]) -> Result<f64, ExprError> {
    match op {
        '+' => Ok(args.iter().copied().sum()),
        '*' => Ok(args.iter().copied().product()),
        '-' => match args {
            [] => Err(ExprError::InvalidOperands),
            [x] => Ok(-x),
            [first, rest @ ..] => Ok(rest.iter().fold(*first, |acc, x| acc - x)),
        },
        '/' => match args {
            [] => Err(ExprError::InvalidOperands),
            [x] => Ok(1.0 / x),
            [first, rest @ ..] => Ok(rest.iter().fold(*first, |acc, x| acc / x)),
        },
        _ => Err(ExprError::InvalidOperator),
    }
}

fn call(op: char, args: Vec<Expr>) -> Expr {
    let mut list = vec![Expr::Operator(op)];
    list.extend(args);
    Expr::List(list)
}

fn num(n: f64) -> Expr {
    Expr::Number(n)
}

// --- tokenizer ---

#[test]
fn tokenize_empty_and_whitespace() {
    assert!(tokenize("").is_empty());
    assert!(tokenize("   \t\n\r").is_empty());
}

#[test]
fn tokenize_skips_unknown_chars() {
    assert_eq!(tokenize("abc"), vec![]);
    assert_eq!(tokenize("foo + bar"), vec![Token::Operator('+')]);
    assert_eq!(ok("(+ 1 2 comments)"), 3.0);
}

#[test]
fn tokenize_each_operator() {
    for op in OPS {
        assert_eq!(tokenize(&op.to_string()), vec![Token::Operator(op)]);
    }
}

#[test]
fn tokenize_parens_and_numbers() {
    assert_eq!(
        tokenize("(+ 13 (* 23 31))"),
        vec![
            Token::LeftParen,
            Token::Operator('+'),
            Token::Number(13.0),
            Token::LeftParen,
            Token::Operator('*'),
            Token::Number(23.0),
            Token::Number(31.0),
            Token::RightParen,
            Token::RightParen,
        ]
    );
    assert_eq!(tokenize("3.14"), vec![Token::Number(3.14)]);
    assert_eq!(tokenize("0.5"), vec![Token::Number(0.5)]);
}

#[test]
fn tokenize_minus_is_operator_not_sign() {
    assert_eq!(
        tokenize("-5"),
        vec![Token::Operator('-'), Token::Number(5.0)]
    );
}

#[test]
fn tokenize_leading_dot_is_skipped() {
    assert_eq!(tokenize(".5"), vec![Token::Number(5.0)]);
}

#[test]
#[should_panic(expected = "invalid number")]
fn tokenize_extra_dots_panic() {
    let _ = tokenize("12.34.56");
}

// --- parser shapes ---

#[test]
fn parse_atoms_and_lists() {
    assert_eq!(parse_src("42").unwrap(), Expr::Number(42.0));
    for op in OPS {
        assert_eq!(parse_src(&op.to_string()).unwrap(), Expr::Operator(op));
    }
    assert_eq!(parse_src("()").unwrap(), Expr::List(vec![]));
    assert_eq!(
        parse_src("(+ 1 (* 2 3))").unwrap(),
        Expr::List(vec![
            Expr::Operator('+'),
            Expr::Number(1.0),
            Expr::List(vec![
                Expr::Operator('*'),
                Expr::Number(2.0),
                Expr::Number(3.0),
            ]),
        ])
    );
}

// --- pass: atoms, whitespace, the demo program ---

#[test]
fn pass_atoms_and_demo() {
    let cases = [
        ("0", 0.0),
        ("42", 42.0),
        ("3.5", 3.5),
        ("(+ 13 (* 23 31))", 726.0),
        ("(+ 13 ( * 23 31)  )", 726.0),
        ("(+  1\t2\n3)", 6.0),
        ("(+1 2)", 3.0),
    ];
    for (src, expected) in cases {
        assert_eq!(ok(src), expected, "{src}");
    }
}

// --- pass/fail: every operator at arity 0, 1, 2, 3 ---

#[test]
fn arithmetic_every_op_every_arity() {
    let args = [24.0, 8.0, 2.0];

    for op in OPS {
        for arity in 0..=args.len() {
            let used = &args[..arity];
            let src = if used.is_empty() {
                format!("({op})")
            } else {
                let body = used
                    .iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                format!("({op} {body})")
            };

            match lisp_apply(op, used) {
                Ok(expected) => assert_eq!(ok(&src), expected, "{src}"),
                Err(e) => assert_eq!(run(&src), Err(RunError::Eval(e)), "{src}"),
            }
        }
    }
}

// --- pass: every nested binary pair, both argument positions ---

#[test]
fn pass_nested_binary_combinations() {
    let (a, b, c) = (24.0, 8.0, 2.0);

    for op1 in OPS {
        for op2 in OPS {
            let inner = lisp_apply(op2, &[a, b]).unwrap();
            let want = lisp_apply(op1, &[inner, c]).unwrap();
            let src = format!("({op1} ({op2} {a} {b}) {c})");
            assert_eq!(ok(&src), want, "{src}");

            let inner = lisp_apply(op2, &[b, c]).unwrap();
            let want = lisp_apply(op1, &[a, inner]).unwrap();
            let src = format!("({op1} {a} ({op2} {b} {c}))");
            assert_eq!(ok(&src), want, "{src}");
        }
    }
}

// --- pass: unary wrap of every binary op ---

#[test]
fn pass_unary_around_binary() {
    let (a, b) = (8.0, 2.0);

    for outer in OPS {
        for inner in OPS {
            let value = lisp_apply(inner, &[a, b]).unwrap();
            let want = lisp_apply(outer, &[value]).unwrap();
            let src = format!("({outer} ({inner} {a} {b}))");
            assert_eq!(ok(&src), want, "{src}");
        }
    }
}

#[test]
fn pass_hand_checked_programs() {
    let cases = [
        ("(+ (* 2 3) (/ 8 2) (- 10 4))", 16.0),
        ("(* (+ 1 2) (+ 3 4))", 21.0),
        ("(- (- 5))", 5.0),
        ("(/ (/ 8))", 8.0),
        ("(+ 1 (+ 2 (+ 3 4)))", 10.0),
        ("(* (* 2 2) (* 2 2))", 16.0),
        ("(+ (* 10 10) (- 3 1) (/ 8 4))", 104.0),
        ("(+ 1.5 2.5)", 4.0),
        ("(* 0.5 8)", 4.0),
        ("(-5)", -5.0),
        ("(/ 1 0)", f64::INFINITY),
        ("(/ 0)", f64::INFINITY),
    ];
    for (src, expected) in cases {
        assert_eq!(ok(src), expected, "{src}");
    }
}

// --- fail patterns: parse ---

#[test]
fn fail_parse_unexpected_eof() {
    let cases = [
        "",
        "   ",
        "\n\t",
        "(",
        "((",
        "(((",
        "(+",
        "(-",
        "(*",
        "(/",
        "(+ 1",
        "(+ 1 2",
        "((+ 1 2)",
        "((+ 1 2",
        "(()",
        "(+ (",
        "(+ (- 1",
    ];
    for src in cases {
        assert_eq!(
            run(src),
            Err(RunError::Parse(ParseError::UnexpectedEof)),
            "{src:?}"
        );
    }
}

#[test]
fn fail_parse_unexpected_right_paren() {
    let cases = [")", ")(", "))", ") + 1", ")()"];
    for src in cases {
        assert_eq!(
            run(src),
            Err(RunError::Parse(ParseError::UnexpectedRightParen)),
            "{src:?}"
        );
    }
}

#[test]
fn fail_parse_trailing_tokens() {
    let cases = [
        "1 2",
        "1 2 3",
        "+ 1",
        "1 +",
        "* 2 3",
        "(+ 1 2) 3",
        "(+ 1 2))",
        "(+ 1 2)))",
        "(+ 1 2) (+ 3 4)",
        "() ()",
        "42 +",
        "(+ 1 2) )",
    ];
    for src in cases {
        assert_eq!(
            run(src),
            Err(RunError::Parse(ParseError::TrailingTokens)),
            "{src:?}"
        );
    }
}

// --- fail patterns: eval ---

#[test]
fn fail_eval_empty_call_and_bare_op() {
    assert_eq!(run("()"), Err(RunError::Eval(ExprError::InvalidOperands)));

    for op in OPS {
        assert_eq!(
            run(&op.to_string()),
            Err(RunError::Eval(ExprError::InvalidOperands)),
            "{op}"
        );
    }

    assert_eq!(run("(-)"), Err(RunError::Eval(ExprError::InvalidOperands)));
    assert_eq!(run("(/)"), Err(RunError::Eval(ExprError::InvalidOperands)));
}

#[test]
fn fail_eval_nested_empty_minus_or_div() {
    for outer in OPS {
        for inner in ['-', '/'] {
            let src = format!("({outer} ({inner}))");
            assert_eq!(
                run(&src),
                Err(RunError::Eval(ExprError::InvalidOperands)),
                "{src}"
            );
        }
    }
}

#[test]
fn fail_eval_head_is_not_operator() {
    let cases = [
        "(1)",
        "(1 2)",
        "(1 + 2)",
        "((+ 1 2))",
        "((+ 1 2) 3)",
        "(())",
        "((()))",
        "(+ (1) 2)",
        "(* 2 (3))",
        "(- ((/ 8 2)))",
    ];
    for src in cases {
        assert_eq!(
            run(src),
            Err(RunError::Eval(ExprError::InvalidOperator)),
            "{src}"
        );
    }
}

#[test]
fn fail_eval_unknown_operator_on_tree() {
    assert_eq!(
        evaluate(&call('%', vec![num(1.0)])),
        Err(ExprError::InvalidOperator)
    );
    assert_eq!(
        evaluate(&Expr::Operator('+')),
        Err(ExprError::InvalidOperands)
    );
    assert_eq!(
        evaluate(&Expr::List(vec![])),
        Err(ExprError::InvalidOperands)
    );
    assert_eq!(evaluate(&num(7.0)), Ok(7.0));
}
