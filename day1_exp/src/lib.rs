use std::collections::BTreeMap;

use crate::{abssyn::Exp, eval::eval, lexer::Lexer, parser::Parser};

pub mod abssyn;
pub mod eval;
pub mod lexer;
pub mod parser;
pub mod token;

pub fn parse_str(s: &str) -> Exp {
    let l = Lexer::new(s.chars());
    let mut p = Parser::new(l);
    p.e()
}

pub fn eval_str(env: BTreeMap<String, i32>, s: &str) -> i32 {
    let e = parse_str(s);
    eval(&env, &e)
}
