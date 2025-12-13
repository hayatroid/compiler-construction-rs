use std::collections::BTreeMap;

use crate::abssyn::Exp;

pub fn eval(env: &BTreeMap<String, i32>, e: &Exp) -> i32 {
    match e {
        Exp::Var(x) => env[x],
        Exp::Int(i) => *i,
        Exp::Plus(e1, e2) => eval(env, e1) + eval(env, e2),
        Exp::Minus(e1, e2) => eval(env, e1) - eval(env, e2),
        Exp::Mul(e1, e2) => eval(env, e1) * eval(env, e2),
        Exp::Div(e1, e2) => eval(env, e1) / eval(env, e2),
    }
}
