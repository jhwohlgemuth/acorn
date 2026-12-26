//! # 🌱 ACORN CLI

extern crate alloc;
use acorn::{
    analyzer::host::discovery,
    io::{env_var_is_truthy, progress_renderer, vocabulary::clear_vocabulary_logs},
    util::constants::env::{CACHE_TTL, NO_LOCAL_DATABASE},
};
use acorn_host::terminal::Label;
use clap::{CommandFactory, Parser};
use clap_verbosity_flag::VerbosityFilter;
use color_eyre::eyre::eyre;
use dotenvy::dotenv;
use owo_colors::OwoColorize;
use std::{env, process::exit};
use tracing::{debug, info};
use tracing_indicatif::writer::{IndicatifWriter, Stderr};
use tracing_log::AsTrace;
use tracing_subscriber::{
    fmt::{self},
    layer::SubscriberExt as __tracing_subscriber_SubscriberExt,
    util::SubscriberInitExt as _,
    EnvFilter,
};
mod assets;
mod cli;
mod commands;
mod io;
#[cfg(feature = "pdf")]
mod template;
use cli::{Arguments, Commands, CompletionShell, ServeCommands, Void};
use commands::{run, DatabaseConfig};

const DISPLAY_LEVEL: bool = true;
const DISPLAY_LINE_NUMBER: bool = false;
const DISPLAY_TARGET: bool = false;
const DISPLAY_THREAD_ID: bool = false;
const DISPLAY_THREAD_NAME: bool = false;
// Environment variables
const LOG_LEVEL: &str = "ACORN_LOG_LEVEL";
fn init_tracing(args: &Arguments) {
    let writer = IndicatifWriter::<Stderr>::new(progress_renderer());
    let shows_status = matches!(
        &args.command,
        Some(
            Commands::Daemon { .. }
                | Commands::Serve {
                    command: Some(ServeCommands::Assistant(_))
                }
        )
    );
    let default_level = match (shows_status, args.verbose.filter()) {
        | (true, VerbosityFilter::Off) => "off".to_string(),
        | (true, VerbosityFilter::Error) => "info".to_string(),
        | (true, VerbosityFilter::Warn) => "debug".to_string(),
        | (true, _) => "trace".to_string(),
        | (false, _) => args.verbose.log_level_filter().as_trace().to_string(),
    };
    let filter = dotenvy::var(LOG_LEVEL)
        .ok()
        .filter(|value| !value.is_empty())
        .map_or_else(|| EnvFilter::new(default_level), EnvFilter::new);
    let format = fmt::layer()
        .with_ansi(true)
        .with_ansi_sanitization(false)
        .with_level(DISPLAY_LEVEL)
        .with_line_number(DISPLAY_LINE_NUMBER)
        .with_target(DISPLAY_TARGET)
        .with_thread_ids(DISPLAY_THREAD_ID)
        .with_thread_names(DISPLAY_THREAD_NAME)
        .without_time()
        .compact()
        .with_writer(writer);
    tracing_subscriber::registry().with(filter).with(format).init();
}
fn main() -> Void {
    color_eyre::install().and_then(|()| {
        dotenv().ok();
        let args = Arguments::parse();
        if args.markdown_help || args.show_completions.is_some() {
            match args.show_completions {
                | Some(shell) => write_completions(shell, &mut std::io::stdout().lock()),
                | None => clap_markdown::print_help_markdown::<Arguments>(),
            }
            Ok(())
        } else {
            init_tracing(&args);
            let Arguments {
                offline,
                threads,
                no_local_database: no_local_database_flag,
                database_backend: ref selected_database_backend,
                database_path: ref configured_database_path,
                clear_cache,
                clear_logs,
                reset_database,
                no_clear_cache,
                cache_ttl,
                ..
            } = args;
            let no_local_database = no_local_database_flag || env_var_is_truthy(NO_LOCAL_DATABASE).unwrap_or(false);
            let database_path = configured_database_path.clone();
            if let Some(ttl) = cache_ttl {
                env::set_var(CACHE_TTL, ttl.to_string());
            }
            let pool_result = if threads > 0 {
                rayon::ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .build_global()
                    .map(|_| debug!("{} {} threads", Label::using(), threads.cyan().bold()))
                    .map_err(|why| eyre!("Initialize thread pool — {why}"))
            } else {
                Ok(())
            };
            let config = DatabaseConfig {
                cache_ttl,
                clear_cache,
                clear_logs: false,
                database_backend: selected_database_backend.as_ref().map(|b| b.to_string()),
                database_path,
                initial_download: true,
                no_clear_cache,
                no_local_database,
                offline,
                reset_database,
            };
            let pre_check = if no_local_database && (reset_database || clear_cache) {
                Err(eyre!("Cannot use --reset-database or --clear-cache with --no-local-database"))
            } else {
                Ok(())
            };
            let logs_cleared = match clear_logs {
                | true => clear_vocabulary_logs()
                    .map_err(color_eyre::eyre::Report::msg)
                    .inspect(|count| info!("{} Cleared {count} vocabulary audit logs", Label::pass()))
                    .map(|_| ()),
                | false => Ok(()),
            };
            let execute = pre_check
                .and(logs_cleared)
                .and(pool_result)
                .and_then(|_| run(&args, offline, &config, threads));
            match execute {
                | Ok(()) => exit(exitcode::OK),
                | Err(report) => {
                    let is_silent = report
                        .downcast_ref::<discovery::OutputFailure>()
                        .is_some_and(|failure| failure.is_silent());
                    if !is_silent {
                        eprintln!("Error: {report:?}");
                    }
                    exit(exitcode::SOFTWARE);
                }
            }
        }
    })
}
fn write_completions(shell: CompletionShell, output: &mut impl std::io::Write) {
    let shell: clap_complete::Shell = shell.into();
    clap_complete::generate(shell, &mut Arguments::command(), "acorn", output);
}

#[cfg(test)]
mod test;
