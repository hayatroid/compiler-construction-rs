use day2_a_lex::tokens::Token;
use logos::Logos;

#[test]
fn it_parses_num_10() {
    let mut l = Token::lexer("10");
    assert_eq!(l.next(), Some(Ok(Token::Num(10))));
}

#[test]
fn it_parses_num_0() {
    let mut l = Token::lexer("0");
    assert_eq!(l.next(), Some(Ok(Token::Num(0))));
}

#[test]
fn it_parses_id_ab0c1d() {
    let mut l = Token::lexer("ab0c1d");
    assert_eq!(l.next(), Some(Ok(Token::Id("ab0c1d".to_string()))));
}

#[test]
fn it_parses_if() {
    let mut l = Token::lexer("if");
    assert_eq!(l.next(), Some(Ok(Token::If)));
}

#[test]
fn it_parses_id_if0() {
    let mut l = Token::lexer("if0");
    assert_eq!(l.next(), Some(Ok(Token::Id("if0".to_string()))));
}

#[test]
fn it_parses_real_12_point_34() {
    let mut l = Token::lexer("12.34");
    assert_eq!(l.next(), Some(Ok(Token::Real(12.34))));
}

#[test]
fn it_parses_real_point_1234() {
    let mut l = Token::lexer(".1234");
    assert_eq!(l.next(), Some(Ok(Token::Real(0.1234))));
}

#[test]
fn it_parses_real_1234_point() {
    let mut l = Token::lexer("1234.");
    assert_eq!(l.next(), Some(Ok(Token::Real(1234.))));
}

#[test]
fn it_parses_id_backtick_if() {
    let mut l = Token::lexer("`if`");
    assert_eq!(l.next(), Some(Ok(Token::Id("if".to_string()))));
}

#[test]
fn it_parses_id_backtick_abc() {
    let mut l = Token::lexer("`abc`");
    assert_eq!(l.next(), Some(Ok(Token::Id("abc".to_string()))));
}

#[test]
fn it_parses_id_backtick_if0() {
    let mut l = Token::lexer("`if0`");
    assert_eq!(l.next(), Some(Ok(Token::Id("if0".to_string()))));
}

#[test]
fn it_fails_to_parse_012() {
    let mut l = Token::lexer("012");
    assert!(l.next().unwrap().is_err());
}
