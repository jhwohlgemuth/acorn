//! Options that command-line apps share.
//!
//! Each type holds one option. Add the ones your app needs to its arguments with `#[command(flatten)]`, and leave out the
//! rest: a flag that does nothing is worse than no flag.
use clap::{
    builder::styling::{Ansi256Color, AnsiColor, Styles},
    Args, CommandFactory, ValueEnum,
};
use clap_complete::Shell;
pub use clap_verbosity_flag::Verbosity;

/// Color of value names in help.
const PLACEHOLDER_COLOR: u8 = 183;
/// How a command prints its result.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum OutputFormat {
    /// Text for people
    #[default]
    Text,
    /// JSON for other programs
    Json,
}
/// `--show-completions`, for the arguments of the app itself.
#[derive(Args, Clone, Copy, Debug, Default, Eq, PartialEq)]
#[command(about = None, long_about = None)]
pub struct Completions {
    /// Write a shell completion script to standard output
    #[arg(long, value_enum, value_name = "SHELL", help_heading = "OPTIONS")]
    pub show_completions: Option<Shell>,
}
/// `--dry-run`, for commands that change files.
#[derive(Args, Clone, Copy, Debug, Default, Eq, PartialEq)]
#[command(about = None, long_about = None)]
pub struct DryRun {
    /// List what would change without writing anything
    #[arg(long, help_heading = "FLAGS")]
    pub dry_run: bool,
}
/// `--format`, for commands that report results.
#[derive(Args, Clone, Copy, Debug, Default, Eq, PartialEq)]
#[command(about = None, long_about = None)]
pub struct Format {
    /// Result format
    #[arg(short, long, value_enum, default_value_t, value_name = "FORMAT", help_heading = "OPTIONS")]
    pub format: OutputFormat,
}
/// `--offline`, for apps that use the network. It works before and after the name of a command.
#[derive(Args, Clone, Copy, Debug, Default, Eq, PartialEq)]
#[command(about = None, long_about = None)]
pub struct Offline {
    /// Do not use the network
    #[arg(short = 'X', long, global = true, help_heading = "FLAGS")]
    pub offline: bool,
}
impl Completions {
    /// Returns the completion script for the app `A`, when the user asked for one.
    #[must_use]
    pub fn script<A: CommandFactory>(&self) -> Option<String> {
        self.show_completions.map(|shell| {
            let mut command = A::command();
            let name = command.get_name().to_string();
            let mut script = Vec::new();
            clap_complete::generate(shell, &mut command, name, &mut script);
            String::from_utf8_lossy(&script).into_owned()
        })
    }
}
/// Help colors, with headings in the app's primary color from the 256-color palette.
///
/// # Examples
/// ```rust
/// use clap::Parser;
///
/// #[derive(Parser)]
/// #[command(styles = acorn_sdk::args::styles(135))]
/// struct Arguments {}
/// ```
#[must_use]
pub const fn styles(primary: u8) -> Styles {
    Styles::styled()
        .header(Ansi256Color(primary).on_default().bold())
        .usage(Ansi256Color(primary).on_default().bold())
        .literal(AnsiColor::White.on_default())
        .placeholder(Ansi256Color(PLACEHOLDER_COLOR).on_default())
}

#[cfg(test)]
mod tests;
