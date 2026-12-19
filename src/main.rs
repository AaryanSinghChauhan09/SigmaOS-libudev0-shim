// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-libudev0-shim — CLI over the libudev0→libudev1 symbol map.
//!
//! Commands:
//!   resolve <symbol>   Show the libudev1 symbol a libudev0 name maps to
//!   check <symbol>     Exit 0 if the symbol is supported, 1 otherwise
//!   list               List all known symbol mappings
//!   version            Print the shim version

use std::process::ExitCode;

use sigmaos_libudev0_shim::Libudev0Shim;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("libudev0-shim: {msg}");
    ExitCode::FAILURE
}

fn usage() -> ! {
    eprintln!(
        "usage: libudev0-shim <command>\n\
         \n\
         commands:\n\
         \x20 resolve <symbol>\n\
         \x20 check <symbol>\n\
         \x20 list\n\
         \x20 version"
    );
    std::process::exit(2);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let shim = Libudev0Shim::new();
    match args[0].as_str() {
        "resolve" => {
            let Some(sym) = args.get(1) else {
                usage();
            };
            match shim.resolve(sym) {
                Ok(mapped) => {
                    println!("{sym} -> {mapped}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "check" => {
            let Some(sym) = args.get(1) else {
                usage();
            };
            match shim.check_symbol(sym) {
                Ok(true) => {
                    println!("supported: {sym}");
                    ExitCode::SUCCESS
                }
                Ok(false) => {
                    eprintln!("unsupported: {sym}");
                    ExitCode::from(1)
                }
                Err(e) => fail(e),
            }
        }
        "list" => {
            for (old, new) in shim.list_mappings() {
                println!("{old} -> {new}");
            }
            ExitCode::SUCCESS
        }
        "version" => {
            println!("libudev0-shim 0.1.0 (libudev1 compat)");
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}
