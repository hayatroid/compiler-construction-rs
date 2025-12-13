#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    Var(String),
    Int(i32),
    LParen,
    RParen,
    Plus,
    Minus,
    Mul,
    Div,
}
