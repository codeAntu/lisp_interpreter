const EQUATION: &str = "(+ 13 (* 23 31))";

#[derive(Debug)]
enum Types {
    Number,
    Operator,
    LeftParen,
    RightParen,
}

#[derive(Debug)]
struct Token {
    token_type: Types,
    value: String,
}

fn main() {
    println!("our equation is: {}", EQUATION);
    let tokens = tokenizer(EQUATION);
    println!("{:#?}", tokens);
}

fn tokenizer(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        match ch {
            '(' => {
                tokens.push(Token {
                    token_type: Types::LeftParen,
                    value: "(".to_string(),
                });
                chars.next();
            }
            ')' => {
                tokens.push(Token {
                    token_type: Types::RightParen,
                    value: ")".to_string(),
                });
                chars.next();
            }
            '+' | '-' | '*' | '/' => {
                tokens.push(Token {
                    token_type: Types::Operator,
                    value: ch.to_string(),
                });
                chars.next();
            }
            '0'..='9' => {
                let mut number = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() || c == '.' {
                        number.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token {
                    token_type: Types::Number,
                    value: number,
                });
            }
            _ => {
                chars.next();
            }
        }
    }

    tokens
}
