mod parser;
mod tokenizer;

const EQUATION: &str = "(+ 13 (* 23 31))";

fn main() {
    println!("our equation is: {}", EQUATION);
    let tokens = tokenizer::tokenize(EQUATION);
    println!("{:#?}", tokens);
    let expr = parser::parse(&tokens).expect("failed to parse expression");
    println!("{:#?}", expr);
}
