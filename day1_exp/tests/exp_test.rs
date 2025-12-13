use std::collections::BTreeMap;

use day1_exp::{abssyn::Exp, eval_str, parse_str};

#[test]
fn it_parses() {
    assert_eq!(
        parse_str("x+y*10"),
        Exp::Plus(
            Box::new(Exp::Var("x".to_string())),
            Box::new(Exp::Mul(
                Box::new(Exp::Var("y".to_string())),
                Box::new(Exp::Int(10))
            ))
        )
    );
}

#[test]
fn it_evaluates() {
    let mut env = BTreeMap::new();
    env.insert("x".to_string(), 1);
    env.insert("y".to_string(), 2);

    assert_eq!(eval_str(env, "x+y"), 3);
}

#[test]
fn it_evaluates_revised() {
    let mut env = BTreeMap::new();
    env.insert("x".to_string(), 1);

    assert_eq!(eval_str(env, "x+y"), 1);
}
