use crate::tokenizer::Token;

#[derive(Debug, PartialEq)]
pub enum Expr {
    Number(f64),
    Operator(char),
    List(Vec<Expr>),
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    UnexpectedEof,
    UnexpectedRightParen,
    TrailingTokens,
}

pub fn parse(tokens: &[Token]) -> Result<Expr, ParseError> {
    let mut pos = 0;
    let expr = parse_expr(tokens, &mut pos)?;
    if pos != tokens.len() {
        return Err(ParseError::TrailingTokens);
    }
    Ok(expr)
}

fn parse_expr(tokens: &[Token], pos: &mut usize) -> Result<Expr, ParseError> {
    match tokens.get(*pos) {
        Some(Token::LeftParen) => {
            *pos += 1;
            let mut list = Vec::new();
            while let Some(token) = tokens.get(*pos) {
                match token {
                    Token::RightParen => {
                        *pos += 1;
                        return Ok(Expr::List(list));
                    }
                    _ => list.push(parse_expr(tokens, pos)?),
                }
            }
            Err(ParseError::UnexpectedEof)
        }
        Some(Token::RightParen) => Err(ParseError::UnexpectedRightParen),
        Some(Token::Operator(op)) => {
            *pos += 1;
            Ok(Expr::Operator(*op))
        }
        Some(Token::Number(num)) => {
            *pos += 1;
            Ok(Expr::Number(*num))
        }
        None => Err(ParseError::UnexpectedEof),
    }
}
