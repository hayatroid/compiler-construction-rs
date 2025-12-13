use logos::Logos;

#[derive(Debug, PartialEq, Logos)]
#[logos(skip r"[ \t\n]+")]
pub enum Token {
    #[regex("[a-z][a-z0-9]*", |lex| lex.slice().to_string())]
    #[regex(r"`[a-z][a-z0-9]*`", |lex| let s = lex.slice(); s[1..s.len() - 1].to_string())]
    Id(String),

    #[regex("0", |lex| lex.slice().parse::<i32>().unwrap())]
    #[regex("[1-9][0-9]*", |lex| lex.slice().parse::<i32>().unwrap())]
    #[regex("0[0-9]+", |_| Err(()))]
    Num(i32),

    #[regex(r"[0-9]+\.[0-9]*|[0-9]*\.[0-9]+", |lex| lex.slice().parse::<f64>().unwrap())]
    Real(f64),

    #[token("if")]
    If,
}
