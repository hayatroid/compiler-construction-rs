use logos::Logos;

#[derive(Debug, PartialEq, Logos)]
#[logos(skip r"[ \t\n]+")]
pub enum Token {
    #[regex("[a-z][a-z0-9]*", |lex| lex.slice().to_string())]
    Id(String),

    #[regex("[0-9]+", |lex| lex.slice().parse::<i32>().unwrap())]
    Num(i32),

    #[regex(r"[0-9]+\.[0-9]*|[0-9]*\.[0-9]+", |lex| lex.slice().parse::<f64>().unwrap())]
    Real(f64),

    #[token("if")]
    If,
}
