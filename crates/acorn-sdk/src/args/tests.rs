use super::*;
use clap::{Parser, Subcommand};

const EVERYTHING_CHECK_HELP: &str = "\
Check a note

Usage: sprout check [OPTIONS]

Options:
  -v, --verbose...  Increase logging verbosity
  -q, --quiet...    Decrease logging verbosity
  -h, --help        Print help (see more with '--help')

FLAGS:
      --dry-run  List what would change without writing anything
  -X, --offline  Do not use the network

OPTIONS:
  -f, --format <FORMAT>  Result format [default: text] [possible values: text, json]
";
const EVERYTHING_HELP: &str = "\
Check notes

Usage: sprout [OPTIONS] [COMMAND]

Commands:
  check  Check a note
  help   Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose...  Increase logging verbosity
  -q, --quiet...    Decrease logging verbosity
  -h, --help        Print help

OPTIONS:
      --show-completions <SHELL>  Write a shell completion script to standard output [possible values: bash, elvish, fish, powershell, zsh]

FLAGS:
  -X, --offline  Do not use the network
";
const STYLED_HELP: &str = "\
Usage: plain

Options:
  -h, --help  Print help
";
/// Commands of [`Everything`].
#[derive(Debug, Subcommand)]
enum Commands {
    /// Check a note
    Check(Check),
}
/// A command with every option that commands share.
#[derive(Args, Debug)]
struct Check {
    #[command(flatten)]
    dry_run: DryRun,
    #[command(flatten)]
    format: Format,
}
#[derive(Debug, Parser)]
#[command(name = "sprout", about = "Check notes", styles = styles(135))]
struct Everything {
    #[command(flatten)]
    completions: Completions,
    #[command(flatten)]
    offline: Offline,
    #[command(flatten)]
    verbose: Verbosity,
    #[command(subcommand)]
    command: Option<Commands>,
}
#[derive(Debug, Parser)]
#[command(name = "plain", styles = styles(28))]
struct Styled {}
impl Everything {
    fn check(&self) -> &Check {
        self.command.as_ref().map(|Commands::Check(check)| check).unwrap()
    }
}
fn help<A: Parser + core::fmt::Debug>(arguments: &[&str]) -> String {
    // Another crate in the build can turn on clap's line wrapping; a width of 0 keeps it off.
    let command = A::command().term_width(0);
    command.try_get_matches_from(arguments).unwrap_err().to_string()
}

#[test]
fn test_completions_cover_every_shell() {
    let mut scripts = Vec::new();
    for shell in Shell::value_variants() {
        let arguments = Everything::try_parse_from(["sprout", "--show-completions", &shell.to_string()]).unwrap();
        let script = arguments.completions.script::<Everything>().unwrap();
        assert!(script.contains("sprout") && script.contains("offline"), "{shell}");
        scripts.push(script);
    }
    scripts.sort_unstable();
    scripts.dedup();
    assert_eq!(scripts.len(), Shell::value_variants().len(), "each shell has its own script");
    assert_eq!(Completions::default().script::<Everything>(), None);
}
#[test]
fn test_help_lists_only_the_options_an_app_takes() {
    assert_eq!(help::<Everything>(&["sprout", "--help"]), EVERYTHING_HELP);
    assert_eq!(help::<Everything>(&["sprout", "check", "-h"]), EVERYTHING_CHECK_HELP);
    assert_eq!(help::<Styled>(&["plain", "--help"]), STYLED_HELP);
}
#[test]
fn test_options_have_quiet_defaults() {
    let arguments = Everything::try_parse_from(["sprout", "check"]).unwrap();
    let check = arguments.check();
    assert!(!arguments.offline.offline && !check.dry_run.dry_run);
    assert_eq!(check.format.format, OutputFormat::Text);
    assert_eq!(arguments.verbose.tracing_level_filter().to_string(), "error");
}
#[test]
fn test_options_parse_before_and_after_a_command() {
    for line in [
        ["sprout", "-X", "-vv", "check", "--dry-run", "-f", "json"],
        ["sprout", "-vv", "check", "-X", "--dry-run", "-f", "json"],
    ] {
        let arguments = Everything::try_parse_from(line).unwrap();
        let check = arguments.check();
        assert!(arguments.offline.offline && check.dry_run.dry_run, "{line:?}");
        assert_eq!(check.format.format, OutputFormat::Json);
        assert_eq!(arguments.verbose.tracing_level_filter().to_string(), "info");
    }
    assert!(Everything::try_parse_from(["sprout", "check", "--format", "xml"]).is_err());
}
#[test]
fn test_styles_color_headings_with_the_primary_color() {
    let shown = |primary| Styled::command().styles(styles(primary)).render_help().ansi().to_string();
    assert_eq!(shown(28).matches("38;5;28m").count(), 2, "the usage line and one heading");
    assert_eq!(shown(135).matches("38;5;135m").count(), 2);
    assert!(!shown(28).contains("38;5;135m"));
}
