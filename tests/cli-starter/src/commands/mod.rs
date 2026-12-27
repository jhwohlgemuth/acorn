//! Command dispatch.
use crate::cli::{Arguments, Commands, Void};
use color_eyre::eyre::eyre;

pub mod check;
/// Runs the selected command.
pub fn run(args: &Arguments) -> Void {
    match &args.command {
        | Some(Commands::Check(options)) => check::run(options),
        | None => Err(eyre!("No command given; see --help")),
    }
}
