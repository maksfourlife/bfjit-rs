use std::ffi::c_int;

use snafu::Snafu;

use crate::{
    ir::IrOp,
    libc::{getchar, putchar},
};

pub const DATA_SIZE: usize = 10_000;

#[repr(C)]
#[derive(Debug)]
pub struct BfState {
    pub dp: usize,
    pub data: Box<[u8; DATA_SIZE]>,
}

pub struct BfStateDisplay<'a> {
    dp: usize,
    data: &'a [u8],
}

impl std::fmt::Display for BfStateDisplay<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "dp = {}, data = {:?}", self.dp, self.data)
    }
}

impl BfState {
    pub fn new() -> Self {
        Self {
            dp: 0,
            data: Box::new([0; DATA_SIZE]),
        }
    }

    pub fn display(&self) -> BfStateDisplay<'_> {
        let pos = self
            .data
            .iter()
            .rposition(|x| *x != 0)
            .map(|x| x + 1)
            .unwrap_or(0);
        BfStateDisplay {
            dp: self.dp,
            data: &self.data[..pos],
        }
    }
}

#[derive(Debug, Snafu)]
pub enum RunError {
    #[snafu(display("out of data bounds"))]
    OutOfDataBounds,
    #[snafu(display("unknown error code: {code}"))]
    Unknown { code: i32 },
}

pub fn interpret(ir: &[IrOp]) -> Result<BfState, RunError> {
    let mut ip = 0;
    let mut state = BfState::new();

    while ip < ir.len() {
        match &ir[ip] {
            IrOp::Inc(n) => {
                state.dp += n;
                // if let Some(diff) = res.dp.checked_sub(res.data.len()) {
                //     res.data.extend(vec![0; diff + 1]);
                // }
            }
            IrOp::Dec(n) => state.dp = state.dp.checked_sub(*n).ok_or(RunError::OutOfDataBounds)?,
            IrOp::Add(n) => {
                let cell = &mut state.data[state.dp];
                (*cell, _) = cell.overflowing_add(*n);
            }
            IrOp::Sub(n) => {
                let cell = &mut state.data[state.dp];
                (*cell, _) = cell.overflowing_sub(*n);
            }
            IrOp::Output => {
                unsafe { putchar(state.data[state.dp] as c_int) };
            }
            IrOp::Accept => state.data[state.dp] = unsafe { getchar() } as u8,
            IrOp::JumpIfZero(index) if state.data[state.dp] == 0 => {
                ip = *index;
                continue;
            }
            IrOp::JumpIfNonZero(index) if state.data[state.dp] != 0 => {
                ip = *index;
                continue;
            }
            _ => {}
        }
        ip += 1;
    }

    Ok(state)
}
