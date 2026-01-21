use std::ffi::c_int;

use dynasmrt::{DynasmApi, DynasmLabelApi, ExecutableBuffer, dynasm};
use snafu::{ResultExt, Snafu};

use crate::{
    interpreter::BfState,
    ir::IrOp,
    libc::{getchar, putchar},
};

#[derive(Debug, Snafu)]
pub enum JitCompileError {
    #[snafu(display("Could not initialize assembly"))]
    InitializeAssembly { source: std::io::Error },
    #[snafu(display("Could not finalize"))]
    Finalize,
}

pub type RunFn = extern "C" fn(state: *mut BfState) -> c_int;

pub struct JitCompilationResult {
    _buf: ExecutableBuffer,
    fun: RunFn,
}

impl JitCompilationResult {
    pub fn run(&self) -> BfState {
        let mut state = BfState::new();
        let _code = (self.fun)(&mut state as *mut _);
        state
    }
}

const OPERATION_SIZE: i32 = 5 * 4;

pub fn jit_compile(ir: &[IrOp]) -> Result<JitCompilationResult, JitCompileError> {
    // let now = std::time::Instant::now();

    let mut ops = dynasmrt::aarch64::Assembler::new().context(InitializeAssemblySnafu)?;

    let getchar_ptr = getchar as usize;
    let putchar_ptr = putchar as usize;

    // println!(
    //     "getchar = {:?}, putchar = {:?}",
    //     getchar_ptr as *const (), putchar_ptr as *const ()
    // );

    dynasm!(ops
        ; ->getchar:
        ; stp   x29, x30, [sp, -16]!
        ; movz  x1, (getchar_ptr as u64 & 0xffff) as _, lsl #0
        ; movk  x1, (getchar_ptr as u64 >> 16 & 0xffff) as _, lsl #16
        ; movk  x1, (getchar_ptr as u64 >> 32 & 0xffff) as _, lsl #32
        ; movk  x1, (getchar_ptr as u64 >> 48 & 0xffff) as _, lsl #48
        ; blr   x1
        ; ldp   x29, x30, [sp], 16
        ; ret
        ; ->putchar:
        ; stp   x29, x30, [sp, -16]!
        ; movz  x1, (putchar_ptr as u64 & 0xffff) as _, lsl #0
        ; movk  x1, (putchar_ptr as u64 >> 16 & 0xffff) as _, lsl #16
        ; movk  x1, (putchar_ptr as u64 >> 32 & 0xffff) as _, lsl #32
        ; movk  x1, (putchar_ptr as u64 >> 48 & 0xffff) as _, lsl #48
        ; blr   x1
        ; ldp   x29, x30, [sp], 16
        ; ret
    );

    let run_fn_offset = ops.offset();

    dynasm!(ops
        ; stp   x29, x30, [sp, -48]! // sp -= 48; str x0, [sp]; str x1, [sp, 8]
        ; str   x0, [sp, 16] // store *state to stack
        ; ldr   x1, [x0]     // load state->dp to x1
        ; ldr   x0, [x0, 8]  // load state->data to x0
    );

    for (i, op) in ir.iter().enumerate() {
        match op {
            IrOp::Inc(n) => {
                dynasm!(ops
                    ; add   x1, x1, *n as u32
                    ; nop
                    ; nop
                    ; nop
                    ; nop
                );
            }
            IrOp::Dec(n) => {
                dynasm!(ops
                    ; sub   x1, x1, *n as u32
                    ; nop
                    ; nop
                    ; nop
                    ; nop
                );
            }
            IrOp::Add(n) => {
                dynasm!(ops
                    ; ldrb  w2, [x0, x1]
                    ; add   w2, w2, *n as _
                    ; strb  w2, [x0, x1]
                    ; nop
                    ; nop
                );
            }
            IrOp::Sub(n) => {
                dynasm!(ops
                    ; ldrb  w2, [x0, x1]
                    ; sub   w2, w2, *n as _
                    ; strb  w2, [x0, x1]
                    ; nop
                    ; nop
                );
            }
            IrOp::Output => {
                dynasm!(ops
                    ; ldrb  w2, [x0, x1]
                    ; stp   x0, x1, [sp, 24]
                    ; mov   w0, w2
                    ; bl    ->putchar
                    ; ldp   x0, x1, [sp, 24]
                );
            }
            IrOp::Accept => {
                dynasm!(ops
                    ; stp   x0, x1, [sp, 24]
                    ; bl    ->getchar
                    ; mov   w2, w0
                    ; ldp   x0, x1, [sp, 24]
                    ; strb  w2, [x0, x1]
                );
            }
            IrOp::JumpIfZero(index) => {
                let offset = (*index as i32 - i as i32) * OPERATION_SIZE - 4;
                dynasm!(ops
                    ; ldrb  w2, [x0, x1]
                    ; cbz   w2, offset
                    ; nop
                    ; nop
                    ; nop
                );
            }
            IrOp::JumpIfNonZero(index) => {
                let offset = (*index as i32 - i as i32) * OPERATION_SIZE - 4;
                dynasm!(ops
                    ; ldrb  w2, [x0, x1]
                    ; cbnz  w2, offset
                    ; nop
                    ; nop
                    ; nop
                );
            } // IrOp::Comment(_) => {}
        }
    }

    dynasm!(ops
        ; ldr   x2, [sp, 16] // load *state to x2
        ; str   x1, [x2]     // store dp to state->dp
        ; ldp   x29, x30, [sp], 48
        ; ret
    );

    let buf = ops.finalize().map_err(|_| JitCompileError::Finalize)?;

    // println!("{:?}", &buf[..]);

    // dbg!(now.elapsed());

    let ptr = buf.ptr(run_fn_offset);

    let fun = unsafe { std::mem::transmute::<*const u8, RunFn>(ptr) };

    Ok(JitCompilationResult { _buf: buf, fun })
}
