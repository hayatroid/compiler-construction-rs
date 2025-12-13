#[derive(Debug, PartialEq, Eq)]
pub enum Exp {
    Var(String),
    Int(i32),
    Plus(Box<Exp>, Box<Exp>),
    Minus(Box<Exp>, Box<Exp>),
    Mul(Box<Exp>, Box<Exp>),
    Div(Box<Exp>, Box<Exp>),
}
