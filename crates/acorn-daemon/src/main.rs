//! Foreground entry point for the ACORN daemon.
#[cfg(target_os = "windows")]
extern crate alloc;
#[cfg(target_os = "linux")]
use acorn_daemon::install::linux;
#[cfg(target_os = "macos")]
use acorn_daemon::install::macos;
#[cfg(target_os = "windows")]
use acorn_daemon::install::windows::{self, ServiceAction};
use acorn_daemon::{run_foreground, TargetPaths};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[cfg(target_os = "windows")]
mod service;

#[derive(Debug, Subcommand)]
enum Command {
    /// Serve authenticated ACORN APIs and scheduled jobs in the foreground.
    Run {
        /// Optional ACRE JSONC path; platform defaults are used when omitted.
        #[arg(value_name = "CONFIG")]
        config: Option<PathBuf>,
    },
    /// Run under Windows Service Control Manager.
    #[cfg(target_os = "windows")]
    Service {
        /// Optional ACRE JSONC path; platform defaults are used when omitted.
        #[arg(value_name = "CONFIG")]
        config: Option<PathBuf>,
    },
    /// Register and start the platform service for this user.
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    Install {
        /// ACRE configuration path.
        #[arg(long)]
        config: PathBuf,
        /// Keep this user's service manager after logout (Linux only).
        #[arg(long)]
        linger: bool,
    },
    /// Remove this user's registered service.
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    Uninstall,
    /// Start this user's registered service.
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    Start,
    /// Stop this user's registered service.
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    Stop,
    /// Restart this user's registered service.
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    Restart,
    /// Show this user's registered service status.
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    Status,
}
#[derive(Debug, Parser)]
#[command(about = "Run persistent ACORN APIs and configured jobs", version)]
struct Cli {
    /// Request macOS administrator authorization through a native dialog for service changes.
    #[cfg(target_os = "macos")]
    #[arg(long, global = true)]
    native_authorization: bool,
    #[command(subcommand)]
    command: Command,
}
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn core::error::Error>> {
    tracing_subscriber::fmt().init();
    let cli = Cli::parse();
    match cli.command {
        | Command::Run { config } => {
            let path = config.map_or_else(|| TargetPaths::resolve().map(|targets| targets.config().to_path_buf()), Ok);
            match path {
                | Ok(path) => run_foreground(path).await.map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
                | Err(error) => Err(Box::new(error) as Box<dyn core::error::Error>),
            }
        }
        #[cfg(target_os = "windows")]
        | Command::Service { config } => {
            let path = config.map_or_else(|| TargetPaths::resolve().map(|targets| targets.config().to_path_buf()), Ok);
            match path {
                | Ok(path) => service::run(path).map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
                | Err(error) => Err(Box::new(error) as Box<dyn core::error::Error>),
            }
        }
        #[cfg(target_os = "linux")]
        | Command::Install { config, linger } => linux::install(&config, linger).map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        #[cfg(target_os = "linux")]
        | Command::Uninstall => linux::uninstall().map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        #[cfg(target_os = "linux")]
        | Command::Start => linux::start().map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        #[cfg(target_os = "linux")]
        | Command::Stop => linux::stop().map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        #[cfg(target_os = "linux")]
        | Command::Restart => linux::restart().map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        #[cfg(target_os = "linux")]
        | Command::Status => linux::status().map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        #[cfg(target_os = "windows")]
        | Command::Install { config, linger } => match linger {
            | true => Err(Box::new(std::io::Error::other("--linger applies only to Linux")) as Box<dyn core::error::Error>),
            | false => windows::install(&config).map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        },
        #[cfg(target_os = "windows")]
        | Command::Uninstall => windows::uninstall().map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        #[cfg(target_os = "windows")]
        | Command::Start => ServiceAction::Start.run().map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        #[cfg(target_os = "windows")]
        | Command::Stop => ServiceAction::Stop.run().map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        #[cfg(target_os = "windows")]
        | Command::Restart => {
            let restarted = ServiceAction::Restart.run();
            restarted.map_err(|error| Box::new(error) as Box<dyn core::error::Error>)
        }
        #[cfg(target_os = "windows")]
        | Command::Status => windows::status().map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        #[cfg(target_os = "macos")]
        | Command::Install { config, linger } => match linger {
            | true => Err(Box::new(std::io::Error::other("--linger applies only to Linux")) as Box<dyn core::error::Error>),
            | false => macos::control(macos::ServiceAction::Install(&config), cli.native_authorization)
                .map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
        },
        #[cfg(target_os = "macos")]
        | Command::Uninstall => {
            macos::control(macos::ServiceAction::Uninstall, cli.native_authorization).map_err(|error| Box::new(error) as Box<dyn core::error::Error>)
        }
        #[cfg(target_os = "macos")]
        | Command::Start => {
            macos::control(macos::ServiceAction::Start, cli.native_authorization).map_err(|error| Box::new(error) as Box<dyn core::error::Error>)
        }
        #[cfg(target_os = "macos")]
        | Command::Stop => {
            macos::control(macos::ServiceAction::Stop, cli.native_authorization).map_err(|error| Box::new(error) as Box<dyn core::error::Error>)
        }
        #[cfg(target_os = "macos")]
        | Command::Restart => {
            macos::control(macos::ServiceAction::Restart, cli.native_authorization).map_err(|error| Box::new(error) as Box<dyn core::error::Error>)
        }
        #[cfg(target_os = "macos")]
        | Command::Status => macos::status().map_err(|error| Box::new(error) as Box<dyn core::error::Error>),
    }
}
