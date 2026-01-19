use std::{ffi::c_int, fs, io::stdin};

use anyhow::Result;
use clap::Parser;
use snafu::Snafu;

unsafe extern "C" {
    unsafe fn putchar(c: c_int) -> c_int;
    unsafe fn getchar() -> c_int;
}

#[derive(Parser)]
struct Args {
    file: Option<String>,
    #[clap(long, short)]
    debug: bool,
    #[clap(long)]
    jit: bool,
}

const NUM_CELLS: usize = 30_000;

fn main() -> Result<()> {
    let args = Args::parse();

    if let Some(file) = args.file {
        let source = fs::read(file)?;
        let result = interpret(&source)?;
        if args.debug {
            println!("{result:?}");
        }
    } else {
        loop {
            let mut source = String::new();
            stdin().read_line(&mut source)?;
            let result = interpret(source.as_bytes())?;
            if args.debug {
                println!("{result:?}");
            }
        }
    }

    Ok(())
}

#[derive(Debug, Snafu)]
enum InterpretError {
    #[snafu(display("data pointer out of bounds"))]
    DataPointerOutOfBounds,
}

#[derive(Debug, Default)]
struct InterpretResult {
    ip: usize,
    dp: usize,
    cells: Vec<u8>,
}

fn interpret(source: &[u8]) -> Result<InterpretResult, InterpretError> {
    if source.is_empty() {
        return Ok(Default::default());
    }

    let mut res = InterpretResult {
        ip: 0,
        dp: 0,
        cells: vec![0],
    };

    while res.ip < source.len() {
        match source[res.ip] {
            b'>' => {
                res.dp += 1;
                if res.dp >= NUM_CELLS {
                    return Err(InterpretError::DataPointerOutOfBounds);
                }
                if res.dp == res.cells.len() {
                    res.cells.push(0);
                }
            }
            b'<' => {
                res.dp = res
                    .dp
                    .checked_sub(1)
                    .ok_or(InterpretError::DataPointerOutOfBounds)?;
            }
            b'+' => {
                let cell = &mut res.cells[res.dp];
                (*cell, _) = cell.overflowing_add(1);
            }
            b'-' => {
                let cell = &mut res.cells[res.dp];
                (*cell, _) = cell.overflowing_sub(1);
            }
            b'.' => {
                // let cell = res.cells[res.dp];
                // let ch = char::from_u32(cell as u32);
                // dbg!(cell, ch);
                unsafe { putchar(res.cells[res.dp] as c_int) };
            }
            b',' => {
                res.cells[res.dp] = unsafe { getchar() } as u8;
            }
            b'[' => {
                if res.cells[res.dp] == 0 {
                    let mut height = 1;
                    while res.ip < source.len() - 1 && height > 0 {
                        res.ip += 1;
                        match source[res.ip] {
                            b'[' => height += 1,
                            b']' => height -= 1,
                            _ => {}
                        }
                    }
                }
            }
            b']' => {
                if res.cells[res.dp] != 0 {
                    let mut height = 1;
                    while res.ip > 0 && height > 0 {
                        res.ip -= 1;
                        match source[res.ip] {
                            b']' => height += 1,
                            b'[' => height -= 1,
                            _ => {}
                        }
                    }
                }
            }

            _ => {}
        }
        res.ip += 1;
    }

    Ok(res)
}
