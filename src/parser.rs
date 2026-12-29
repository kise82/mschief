extern crate alloc;

use alloc::boxed::Box;

use crate::tokens::Token;

pub type NodePtr<'a> = Box<AstNode<'a>>;

#[derive(Debug, PartialEq)]
pub enum AstNode<'a> {
    Literal(Token<'a>),
    Unary {
        op: Token<'a>,
        operand: NodePtr<'a>,
    },
    Binary {
        op: Token<'a>,
        lhs: NodePtr<'a>,
        rhs: NodePtr<'a>,
    },
}

impl<'a> AstNode<'a> {
    pub const fn new_literal(literal: Token<'a>) -> Self {
        Self::Literal(literal)
    }

    pub const fn new_unary(op: Token<'a>, operand: NodePtr<'a>) -> Self {
        Self::Unary { op, operand }
    }

    pub const fn new_binary(op: Token<'a>, lhs: NodePtr<'a>, rhs: NodePtr<'a>) -> Self {
        Self::Binary { op, lhs, rhs }
    }
}

#[allow(dead_code)]
mod prec {
    use super::Token;

    pub const fn unary(op: Token<'_>) -> (i8, i8) {
        match op {
            _ => (-1, -1),
        }
    }

    pub const fn binary(op: Token<'_>) -> (i8, i8) {
        match op {
            _ => (-1, -1),
        }
    }
}
