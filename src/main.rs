use lisp_interpreter::{evaluator, parser, tokenizer};

const EQUATION: &str = "(-)";

fn main() {
    println!("our equation is: {}", EQUATION);
    let tokens = tokenizer::tokenize(EQUATION);
    println!("{:#?}", tokens);
    let expr = parser::parse(&tokens).expect("failed to parse expression");
    println!("{:#?}", expr);
    let result = evaluator::evaluate(&expr).expect("failed to evaluate expression");
    println!("result: {}", result);
}
