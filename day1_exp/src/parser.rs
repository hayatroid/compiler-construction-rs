// E -> TE'
// E' -> +TE' | -TE' | ε
// T -> FT'
// T' -> *FT' | /FT' | ε
// F -> Var | Int | (E)

use crate::{abssyn::Exp, token::Token};

pub struct Parser<I: Iterator<Item = Token>> {
    src: std::iter::Peekable<I>,
}

impl<I: Iterator<Item = Token>> Parser<I> {
    pub fn new(src: I) -> Self {
        Self {
            src: src.peekable(),
        }
    }

    fn eat(&mut self, token: Token) {
        assert_eq!(self.src.next(), Some(token)); // consume with assertion
    }

    pub fn e(&mut self) -> Exp {
        let t = self.t();
        self.e_prime(t)
    }

    fn e_prime(&mut self, t_pre: Exp) -> Exp {
        match self.src.peek() {
            Some(Token::Plus) => {
                self.eat(Token::Plus);
                let t = self.t();
                self.e_prime(Exp::Plus(Box::new(t_pre), Box::new(t)))
            }
            Some(Token::Minus) => {
                self.eat(Token::Minus);
                let t = self.t();
                self.e_prime(Exp::Minus(Box::new(t_pre), Box::new(t)))
            }
            Some(Token::RParen) | None => t_pre,
            _ => unreachable!(),
        }
    }

    fn t(&mut self) -> Exp {
        let f = self.f();
        self.t_prime(f)
    }

    fn t_prime(&mut self, f_pre: Exp) -> Exp {
        match self.src.peek() {
            Some(Token::Mul) => {
                self.eat(Token::Mul);
                let f = self.f();
                self.t_prime(Exp::Mul(Box::new(f_pre), Box::new(f)))
            }
            Some(Token::Div) => {
                self.eat(Token::Div);
                let f = self.f();
                self.t_prime(Exp::Div(Box::new(f_pre), Box::new(f)))
            }
            Some(Token::Plus) | Some(Token::Minus) | Some(Token::RParen) | None => f_pre,
            _ => unreachable!(),
        }
    }

    fn f(&mut self) -> Exp {
        match self.src.next() {
            Some(Token::Var(s)) => Exp::Var(s),
            Some(Token::Int(i)) => Exp::Int(i),
            Some(Token::LParen) => {
                let f = self.e();
                self.eat(Token::RParen);
                f
            }
            _ => unreachable!(),
        }
    }
}
