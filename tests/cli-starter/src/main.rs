//! Example CLI built to ACORN conventions.
use acorn_sdk::{logging, terminal::write_stdout};
use clap::Parser;
use std::process::ExitCode;

mod cli;
mod commands;
use cli::Arguments;

fn main() -> ExitCode {
    let args = Arguments::parse();
    let level = args.verbose.tracing_level_filter();
    logging::run("SPROUT_LOG_LEVEL", level, || match args.completions.script::<Arguments>() {
        | Some(script) => {
            write_stdout(script);
            Ok(())
        }
        | None => commands::run(&args),
    })
}
