// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;

use std::io::{self, IsTerminal};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let [only] = args.as_slice() {
        if only == "--help" || only == "-h" {
            println!(
                "Usage: comp [PATCH | GIT DIFF ARGS...]\n\
                 With no arguments, read a patch from stdin or show the working-tree diff."
            );
            return ExitCode::SUCCESS;
        }
    }
    let stdin = io::stdin();
    match cli::read_diff(
        &args,
        stdin.is_terminal(),
        stdin.lock(),
        std::env::var_os("COMP_DIFF_PATH"),
        std::env::var_os("COMP_DIFF_TEXT"),
    ) {
        Ok(text) => {
            rust_comp_lib::run_with_initial_diff(&text);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("comp: {error}");
            ExitCode::FAILURE
        }
    }
}
