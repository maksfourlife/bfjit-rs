use std::{fs, io::stdin};

use anyhow::Result;
use clap::Parser;

use crate::{
    ir::{compile_ir, run_ir},
    tokens::Tokenizable,
};

mod ir;
mod libc;
mod tokens;

#[derive(Parser)]
struct Args {
    file: Option<String>,
    #[clap(long, short)]
    debug: bool,
    #[clap(long)]
    jit: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if let Some(file) = args.file {
        let source = fs::read_to_string(file)?;
        let ops = compile_ir(source.chars().tokenize())?;
        let res = run_ir(&ops)?;
        if args.debug {
            println!("{res:?}");
        }
    } else {
        loop {
            let mut source = String::new();
            stdin().read_line(&mut source)?;
            let ops = compile_ir(source.chars().tokenize())?;
            let res = run_ir(&ops)?;
            if args.debug {
                println!("{res:?}");
            }
        }
    }

    Ok(())
}
