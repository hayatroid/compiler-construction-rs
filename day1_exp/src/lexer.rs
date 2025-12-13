use itertools::Itertools;

use crate::token::Token;

pub struct Lexer<I: Iterator<Item = char>> {
    src: std::iter::Peekable<I>,
}

impl<I: Iterator<Item = char>> Lexer<I> {
    pub fn new(src: I) -> Self {
        Self {
            src: src.peekable(),
        }
    }
}

impl<I: Iterator<Item = char>> Iterator for Lexer<I> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        Some(match self.src.peek()? {
            c if c.is_ascii_alphabetic() => Token::Var(
                self.src
                    .peeking_take_while(|c| c.is_ascii_alphabetic())
                    .collect(),
            ),
            c if c.is_ascii_digit() => Token::Int(
                self.src
                    .peeking_take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse()
                    .unwrap(),
            ),
            _ => match self.src.next()? {
                '(' => Token::LParen,
                ')' => Token::RParen,
                '+' => Token::Plus,
                '-' => Token::Minus,
                '*' => Token::Mul,
                '/' => Token::Div,
                _ => unreachable!(),
            },
        })
    }
}
