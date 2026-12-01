use crate::cli::arguments::bot::EventSource;
use acorn::{
    io::{api::gitlab::WebhookOptions, ContainerTarget, Executor},
    util::constants::env::{CI_SERVER_HOST, GITLAB_CONTAINER_ENV},
};
use acorn_cmd::{args, cmd};
use acorn_host::terminal::Label;
use acorn_schema::validation::Validate;
use color_eyre::eyre::{eyre, Report, Result};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};
use tracing::{error, info};

fn bind_port(bind: &str) -> Option<u16> {
    bind.rsplit_once(':')
        .and_then(|(_, port)| port.parse().ok())
        .or_else(|| bind.parse().ok())
}
fn configuration_volume(arguments: Vec<OsString>, volume: Option<&str>) -> Vec<OsString> {
    arguments
        .into_iter()
        .map(|argument| {
            let configuration_mount = volume.is_some()
                && argument
                    .to_str()
                    .is_some_and(|value| value.starts_with("type=bind,source=") && value.ends_with("target=/etc/acorn/.acorn,readonly"));
            match volume {
                | Some(volume) if configuration_mount => OsString::from(format!("type=volume,source={volume},target=/etc/acorn,readonly")),
                | _ => argument,
            }
        })
        .collect()
}
#[allow(clippy::too_many_arguments)]
fn create_bot_args(
    identifier: &str,
    container_name: &str,
    image: &str,
    event_source: EventSource,
    register_webhook: bool,
    detach: bool,
    bind: Option<&str>,
    poll_interval: Option<u64>,
    after: Option<&str>,
    domain: Option<&str>,
    public_url: Option<&str>,
    config: Option<&Path>,
    volume: Option<&str>,
) -> Vec<OsString> {
    let port = bind.and_then(bind_port).unwrap_or(3000);
    let internal_bind = format!("0.0.0.0:{port}");
    let published = published_binding(bind, port);
    let volume = volume.map(str::to_string).unwrap_or_else(|| format!("acorn-bot-{identifier}-state"));
    let environment_args = GITLAB_CONTAINER_ENV
        .into_iter()
        .filter(|name| std::env::var(name).is_ok_and(|value| !value.trim().is_empty()))
        .flat_map(|name| args!["--env", name])
        .collect::<Vec<_>>();
    let domain_args = domain.map_or_else(|| args![], |domain| args!["--env", format!("{CI_SERVER_HOST}={domain}")]);
    let poll_args = poll_interval.map_or_else(|| args![], |interval| args!["--poll-interval", interval.to_string()]);
    let after_args = after.map_or_else(|| args![], |after| args!["--after", after]);
    let public_url_args = public_url.map_or_else(|| args![], |public_url| args!["--public-url", public_url]);
    let register_args = if register_webhook { args!["--register-webhook"] } else { args![] };
    let config_mount_args = config.map_or_else(
        || args![],
        |path| {
            args![
                "--mount",
                format!("type=bind,source={},target=/etc/acorn/.acorn,readonly", path.display())
            ]
        },
    );
    let config_args = config.map_or_else(|| args![], |_| args!["--config", "/etc/acorn/.acorn"]);
    let detach_args = if detach { args!["--detach"] } else { args![] };
    args![
        "run",
        ..detach_args,
        ("--name", container_name),
        ("--restart", "always"),
        ("--publish", published),
        ("--mount", format!("type=volume,source={volume},target=/var/lib/acorn")),
        ("--env", "ACORN_DATABASE_PATH=/var/lib/acorn/acorn.db"),
        ..environment_args,
        ..domain_args,
        ..config_mount_args,
        image,
        "serve",
        "bot",
        identifier,
        ("--bind", internal_bind),
        ("--event-source", event_source.to_string()),
        ..poll_args,
        ..after_args,
        ..public_url_args,
        ..register_args,
        ..config_args
    ]
}
fn published_binding(bind: Option<&str>, port: u16) -> String {
    let host = bind
        .filter(|value| value.parse::<u16>().is_err())
        .map(|value| value.rsplit_once(':').map(|(host, _)| host).unwrap_or(value));
    match host {
        | Some("localhost") => format!("127.0.0.1:{port}:{port}"),
        | Some(host) => format!("{host}:{port}:{port}"),
        | None => format!("{port}:{port}"),
    }
}
#[allow(clippy::too_many_arguments)]
pub async fn run(
    identifier: &str,
    name: &Option<String>,
    image: &Option<String>,
    runtime: &Option<Executor>,
    bind: &Option<String>,
    poll_interval: &Option<u64>,
    after: &Option<String>,
    domain: &Option<String>,
    event_source: EventSource,
    public_url: &Option<String>,
    register_webhook: bool,
    config: &Option<PathBuf>,
    volume: &Option<String>,
    target: Option<&ContainerTarget>,
    detach: bool,
    config_volume: &Option<String>,
) -> Result<(), Report> {
    let selected = runtime.as_ref().unwrap_or(&Executor::Docker);
    let container_name = name.clone().unwrap_or(format!("acorn-bot-{identifier}"));
    let image_tag = image.as_deref().unwrap_or("acorn:latest");
    let webhook_options = WebhookOptions::from_env(public_url.as_deref());
    let webhooks_enabled = event_source.is_webhook() || event_source.is_hybrid() || register_webhook;
    let validated = if webhooks_enabled {
        webhook_options.validate().map_err(Report::from)
    } else {
        Ok(())
    };
    let is_valid = target.map_or(Ok(()), |target| target.validate_runtime(selected)).and_then(|()| {
        let valid_configuration_volume = config_volume.as_ref().is_none_or(|name| {
            config.is_some()
                && !name.is_empty()
                && name.len() <= 128
                && name.starts_with(|c: char| c.is_ascii_alphanumeric())
                && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
        });
        if valid_configuration_volume {
            Ok(())
        } else {
            Err(eyre!("Configuration volume requires --config and a simple Docker volume name"))
        }
    });
    match (is_valid, selected.is_available(), validated) {
        | (Ok(()), false, _) => {
            let err = eyre!("{selected} is required to create a bot container but was not found");
            error!("=> {} {err}", Label::fail());
            Err(err)
        }
        | (Ok(()), true, Ok(())) => {
            let command = create_bot_args(
                identifier,
                &container_name,
                image_tag,
                event_source,
                register_webhook,
                detach,
                bind.as_deref(),
                *poll_interval,
                after.as_deref(),
                domain.as_deref(),
                public_url.as_deref(),
                config.as_deref(),
                volume.as_deref(),
            );
            let command = configuration_volume(command, config_volume.as_deref());
            let container_args = match target {
                | Some(t) => t.to_runtime_args(selected, command),
                | None => command,
            };
            match cmd!(selected, container_args) {
                | Ok(output) if output.status.success() => {
                    info!("{} Bot container '{container_name}' created", Label::pass());
                    Ok(())
                }
                | Ok(output) => {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    let err = eyre!("Failed to create bot container — {stderr}");
                    error!("=> {} {err}", Label::fail());
                    Err(err)
                }
                | Err(why) => {
                    let err = eyre!("Failed to spawn {selected} — {why}");
                    error!("=> {} {err}", Label::fail());
                    Err(err)
                }
            }
        }
        | (Err(why), _, _) | (_, true, Err(why)) => Err(why),
    }
}

#[cfg(test)]
mod tests;
