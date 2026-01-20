use std::ffi::c_int;

use snafu::Snafu;

use crate::{
    libc::{getchar, putchar},
    tokens::Token,
};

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
    Comment(Vec<char>),
}

impl IrOp {
    fn from_token(token: Token) -> Self {
        match token {
            Token::Inc => Self::Inc(1),
            Token::Dec => Self::Dec(1),
            Token::Add => Self::Add(1),
            Token::Sub => Self::Sub(1),
            Token::Output => Self::Output,
            Token::Accept => Self::Accept,
            Token::Comment(ch) => Self::Comment(vec![ch]),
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
            (Self::Comment(comment), Token::Comment(ch)) => {
                comment.push(ch);
                true
            }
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
}

pub fn compile_ir<I>(tokens: I) -> Result<Vec<IrOp>, CompileIrError>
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
                    ops.push(IrOp::from_token(token));
                }
            }
        }
    }

    Ok(ops)
}

#[derive(Debug)]
pub struct RunResult {
    pub ip: usize,
    pub dp: usize,
    pub cells: Vec<u8>,
}

#[derive(Debug, Snafu)]
pub enum RunError {
    #[snafu(display("out of data bounds"))]
    OutOfDataBounds,
}

pub fn run_ir(ir: &[IrOp]) -> Result<RunResult, RunError> {
    let mut res = RunResult {
        ip: 0,
        dp: 0,
        cells: vec![0],
    };

    while res.ip < ir.len() {
        match &ir[res.ip] {
            IrOp::Inc(n) => {
                res.dp += n;
                if let Some(diff) = res.dp.checked_sub(res.cells.len()) {
                    res.cells.extend(vec![0; diff + 1]);
                }
            }
            IrOp::Dec(n) => res.dp = res.dp.checked_sub(*n).ok_or(RunError::OutOfDataBounds)?,
            IrOp::Add(n) => {
                let cell = &mut res.cells[res.dp];
                (*cell, _) = cell.overflowing_add(*n);
            }
            IrOp::Sub(n) => {
                let cell = &mut res.cells[res.dp];
                (*cell, _) = cell.overflowing_sub(*n);
            }
            IrOp::Output => {
                unsafe { putchar(res.cells[res.dp] as c_int) };
            }
            IrOp::Accept => res.cells[res.dp] = unsafe { getchar() } as u8,
            IrOp::JumpIfZero(index) if res.cells[res.dp] == 0 => {
                res.ip = *index;
                continue;
            }
            IrOp::JumpIfNonZero(index) if res.cells[res.dp] != 0 => {
                res.ip = *index;
                continue;
            }
            _ => {}
        }
        res.ip += 1;
    }

    Ok(res)
}
