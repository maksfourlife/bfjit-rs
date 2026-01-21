use snafu::Snafu;

use crate::tokens::Token;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IrOp {
    Inc(usize),
    Dec(usize),
    Add(u8),
    Sub(u8),
    Output,
    Accept,
    JumpIfZero(usize),
    JumpIfNonZero(usize),
    // Comment(Vec<char>),
}

impl IrOp {
    fn from_token(token: Token) -> Option<Self> {
        match token {
            Token::Inc => Some(Self::Inc(1)),
            Token::Dec => Some(Self::Dec(1)),
            Token::Add => Some(Self::Add(1)),
            Token::Sub => Some(Self::Sub(1)),
            Token::Output => Some(Self::Output),
            Token::Accept => Some(Self::Accept),
            // Token::Comment(ch) => Self::Comment(vec![ch]),
            Token::Comment(_) => None,
            Token::JumpIfZero | Token::JumpIfNonZero => panic!("can't use jump tokens here"),
        }
    }

    fn merge(&mut self, token: Token) -> bool {
        match (&mut *self, token) {
            (Self::Add(n), Token::Add) => {
                *self = Self::Add(n.overflowing_add(1).0);
                true
            }
            (Self::Add(n), Token::Sub) => {
                *self = n.checked_sub(1).map(Self::Add).unwrap_or(Self::Sub(1));
                true
            }
            (Self::Sub(n), Token::Add) => {
                *self = n.checked_sub(1).map(Self::Sub).unwrap_or(Self::Add(1));
                true
            }
            (Self::Sub(n), Token::Sub) => {
                *self = Self::Sub(n.overflowing_add(1).0);
                true
            }
            (Self::Inc(n), Token::Inc) => {
                *n += 1;
                true
            }
            (Self::Inc(n), Token::Dec) => {
                *self = n.checked_sub(1).map(Self::Inc).unwrap_or(Self::Dec(1));
                true
            }
            (Self::Dec(n), Token::Inc) => {
                *self = n.checked_sub(1).map(Self::Dec).unwrap_or(Self::Inc(1));
                true
            }
            (Self::Dec(n), Token::Dec) => {
                *n += 1;
                true
            }
            // (Self::Comment(comment), Token::Comment(ch)) => {
            //     comment.push(ch);
            //     true
            // }
            _ => false,
        }
    }
}

#[derive(Debug, Snafu)]
pub enum CompileIrError {
    #[snafu(display("no matching jump if zero token"))]
    NoMatchingJumpIfZeroToken,
    #[snafu(display("expected jump if zero op"))]
    ExpectedJumpIfZeroOp,
    #[snafu(display("unmatched jump if zero token"))]
    UnmatchedJumpIfZeroToken,
}

pub fn compile_to_ir<I>(tokens: I) -> Result<Vec<IrOp>, CompileIrError>
where
    I: Iterator<Item = Token>,
{
    let mut ops: Vec<IrOp> = vec![];
    let mut stack: Vec<usize> = vec![];

    for token in tokens {
        match token {
            Token::JumpIfZero => {
                stack.push(ops.len());
                ops.push(IrOp::JumpIfZero(usize::MAX));
            }
            Token::JumpIfNonZero => {
                let jump_zero_index = stack
                    .pop()
                    .ok_or(CompileIrError::NoMatchingJumpIfZeroToken)?;

                let ops_len = ops.len();

                let IrOp::JumpIfZero(x) = &mut ops[jump_zero_index] else {
                    return Err(CompileIrError::ExpectedJumpIfZeroOp);
                };

                *x = ops_len + 1;

                ops.push(IrOp::JumpIfNonZero(jump_zero_index + 1));
            }
            token => {
                if let Some(last) = ops.last_mut()
                    && last.merge(token)
                {
                } else {
                    ops.extend(IrOp::from_token(token));
                }
            }
        }
    }

    if !stack.is_empty() {
        return Err(CompileIrError::UnmatchedJumpIfZeroToken);
    }

    Ok(ops)
}
