use std::{fs, io::stdin};

use anyhow::Result;
use clap::Parser;

use crate::{interpreter::interpret, ir::compile_to_ir, jit::jit_compile, tokens::Tokenizable};

mod interpreter;
mod ir;
mod jit;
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

    if let Some(file) = &args.file {
        let source = fs::read_to_string(file)?;
        exec(&args, &source)?;
    } else {
        loop {
            let mut source = String::new();
            stdin().read_line(&mut source)?;
            exec(&args, &source)?;
        }
    }

    Ok(())
}

fn exec(args: &Args, source: &str) -> Result<()> {
    let ops = compile_to_ir(source.chars().tokenize())?;
    if args.debug {
        println!("{ops:?}");
    }
    let res = if args.jit {
        let res = jit_compile(&ops)?;
        res.run()
    } else {
        interpret(&ops)
    };
    match res {
        Ok(state) => {
            if args.debug {
                println!("{}", state.display());
            }
        }
        Err(err) => {
            eprintln!("Error: {err}");
        }
    }
    Ok(())
}
