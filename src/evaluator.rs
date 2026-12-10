use crate::parser::Expr;

#[derive(Debug, PartialEq)]
pub enum ExprError {
    InvalidOperator,
    InvalidOperands,
}

fn apply_builtin(op: char, args: &[f64]) -> Result<f64, ExprError> {
    match op {
        '+' => Ok(args.iter().sum()),
        '*' => Ok(args.iter().product()),
        '-' => match args {
            [] => Err(ExprError::InvalidOperands),
            [x] => Ok(-x),
            [first, rest @ ..] => Ok(rest.iter().fold(*first, |acc, &x| acc - x)),
        },
        '/' => match args {
            [] => Err(ExprError::InvalidOperands),
            [x] => Ok(1.0 / x),
            [first, rest @ ..] => Ok(rest.iter().fold(*first, |acc, &x| acc / x)),
        },
        _ => Err(ExprError::InvalidOperator),
    }
}

pub fn evaluate(expr: &Expr) -> Result<f64, ExprError> {
    match expr {
        Expr::Number(n) => Ok(*n),
        Expr::Operator(_) => Err(ExprError::InvalidOperands),
        Expr::List(list) => {
            let (head, rest) = list.split_first().ok_or(ExprError::InvalidOperands)?;
            let Expr::Operator(op) = head else {
                return Err(ExprError::InvalidOperator);
            };

            let args = rest
                .iter()
                .map(evaluate)
                .collect::<Result<Vec<f64>, ExprError>>()?;
            apply_builtin(*op, &args)
        }
    }
}
