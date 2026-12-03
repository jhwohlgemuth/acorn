use super::*;

fn settings() -> Settings {
    Settings {
        context: None,
        event_source: EventSource::Poll,
        webhook: None,
        image: format!("registry.example.org/acorn@sha256:{}", "a".repeat(64)),
        name: "fixture-bot".into(),
        origin: "https://code.ornl.gov".into(),
        profile: "default".into(),
        observation_profile: "bot".into(),
        observation_origin: None,
        project: 42,
        port: 3000,
        interval: 30,
    }
}

#[test]
fn test_bot_settings_refuse_unpinned_images_and_unscoped_origins() {
    for image in ["acorn:latest", "--privileged", "registry.example.org/acorn@sha256:abc"] {
        assert!(Settings {
            image: image.into(),
            ..settings()
        }
        .validate()
        .is_err());
    }
    for origin in [
        "http://code.ornl.gov",
        "https://user@code.ornl.gov",
        "https://code.ornl.gov/path",
        "https://code.ornl.gov?token=x",
    ] {
        assert!(Settings {
            origin: origin.into(),
            ..settings()
        }
        .validate()
        .is_err());
    }
    let mut value = serde_json::to_value(settings()).unwrap();
    value.as_object_mut().unwrap().insert("host".into(), json!("ssh://unreviewed"));
    assert!(serde_json::from_value::<Settings>(value).is_err());
    assert!(Settings { port: 80, ..settings() }.validate().is_err());
    assert!(Settings {
        name: "../escape".into(),
        ..settings()
    }
    .validate()
    .is_err());
}
#[test]
#[cfg(unix)]
fn test_fixed_companion_receives_scoped_environment_and_persistent_snapshot() {
    let body = format!(
        r#"if [ "$1" = '--version' ]; then
printf 'acorn-cli {}\n'
else
[ "$GITLAB_TOKEN" = 'fixture-gitlab' ] && [ "$ACORN_BOT_OBSERVATION_TOKEN" = 'fixture-observation' ] && [ -z "$GITLAB_WEBHOOK_TOKEN" ] && [ "$DOCKER_CONTEXT" = default ] && printf '%s\n' "$@" > "$(dirname "$0")/arguments"
fi"#,
        env!("CARGO_PKG_VERSION")
    );
    let (_guard, fixture, companion, digest) = crate::command::tests::fixture(&body);
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("source.json");
    fs::write(&source, "{}").unwrap();
    let prepared = Prepared::preview(settings(), &source, directory.path()).unwrap();
    let review = prepared.review();
    let destination = prepared.destination.clone();
    let result = prepared
        .apply(
            &companion,
            &digest,
            &review,
            true,
            ("fixture-gitlab", "fixture-observation", None),
            CancellationToken::new(),
        )
        .unwrap();
    assert_eq!(result.get("status").and_then(Value::as_str), Some("created"));
    assert_eq!(fs::read_to_string(destination.join("configuration.json")).unwrap(), "{}");
    let arguments = fs::read_to_string(fixture.path().join("arguments")).unwrap();
    assert!(arguments.contains("create\nbot\n42\n"));
    assert!(arguments.contains("--bind\n127.0.0.1:3000\n"));
    assert!(arguments.contains("--event-source\npoll\n"));
    assert!(arguments.contains("--domain\ncode.ornl.gov\n"));
    assert!(!arguments.contains("fixture-gitlab"));
    assert!(!arguments.contains("fixture-observation"));
    assert!(!arguments.contains("--register-webhook"));
}
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn test_preview_is_effect_free_and_apply_refuses_changed_source_or_authority() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("source.json");
    fs::write(&source, "{}").unwrap();
    let prepare = || Prepared::preview(settings(), &source, directory.path()).unwrap();
    let prepared = prepare();
    let destination = prepared.destination.clone();
    let review = prepared.review();
    assert!(!destination.exists());
    assert_eq!(
        prepared.view().get("observation_origin").and_then(Value::as_str),
        Some("http://127.0.0.1:3000")
    );
    assert!(prepared
        .apply(
            Path::new("missing"),
            "",
            &review,
            false,
            ("fixture-gitlab", "fixture-observation", None),
            CancellationToken::new()
        )
        .unwrap_err()
        .contains("authorize"));
    let prepared = prepare();
    assert!(prepared
        .apply(
            Path::new("missing"),
            "",
            "stale",
            true,
            ("fixture-gitlab", "fixture-observation", None),
            CancellationToken::new()
        )
        .unwrap_err()
        .contains("authorize"));
    let prepared = prepare();
    let review = prepared.review();
    assert!(prepared
        .apply(
            Path::new("missing"),
            "",
            &review,
            true,
            ("same-token", "same-token", None),
            CancellationToken::new()
        )
        .unwrap_err()
        .contains("distinct"));
    let prepared = prepare();
    let review = prepared.review();
    fs::write(&source, "{\"name\":\"changed\"}").unwrap();
    assert!(prepared
        .apply(
            Path::new("missing"),
            "",
            &review,
            true,
            ("fixture-gitlab", "fixture-observation", None),
            CancellationToken::new()
        )
        .unwrap_err()
        .contains("changed"));
    assert!(!destination.exists());
    fs::create_dir(&destination).unwrap();
    assert!(Prepared::preview(settings(), &source, directory.path()).is_err());
}
#[cfg(unix)]
#[test]
fn test_webhook_command_keeps_secrets_out_of_arguments() {
    let signing = BASE64.encode(&[7; 32]);
    let body = format!(
        r#"if [ "$1" = --version ]; then echo 'acorn-cli {}'; exit; fi
[ "$GITLAB_WEBHOOK_TOKEN" = fixture-hook ] && [ "$GITLAB_WEBHOOK_SIGNING_TOKEN" = '{}' ] && [ "$DOCKER_CONTEXT" = default ] || exit 5
printf '%s\n' "$@" > "$(dirname "$0")/arguments""#,
        env!("CARGO_PKG_VERSION"),
        signing
    );
    let (_guard, fixture, companion, digest) = crate::command::tests::fixture(&body);
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("source.json");
    fs::write(&source, "{}").unwrap();
    let selected = Settings {
        context: None,
        event_source: EventSource::Hybrid,
        webhook: Some(Webhook {
            origin: "https://bot.example.org".into(),
            profile: "hook".into(),
            signing_profile: "signing".into(),
            register: true,
        }),
        ..settings()
    };
    let prepared = Prepared::preview(selected, &source, directory.path()).unwrap();
    assert_eq!(
        prepared.view().pointer("/webhook/receiver").unwrap(),
        "https://bot.example.org/webhooks/gitlab"
    );
    let review = prepared.review();
    prepared
        .apply(
            &companion,
            &digest,
            &review,
            true,
            ("fixture-gitlab", "fixture-observation", Some(("fixture-hook", &signing))),
            CancellationToken::new(),
        )
        .unwrap();
    let arguments = fs::read_to_string(fixture.path().join("arguments")).unwrap();
    assert!(arguments.contains("--event-source\nhybrid\n"));
    assert!(arguments.contains("--public-url\nhttps://bot.example.org\n"));
    assert!(arguments.contains("--register-webhook\n"));
    assert!(arguments.contains("--bind\n127.0.0.1:3000\n"));
    assert!(!arguments.contains("fixture-hook"));
    assert!(!arguments.contains(&signing));
}
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn test_webhook_settings_require_exact_receiver_authority() {
    assert!(Settings {
        context: None,
        event_source: EventSource::Webhook,
        ..settings()
    }
    .validate()
    .is_err());
    for origin in [
        "http://bot.example.org",
        "https://bot.example.org/path",
        "https://user@bot.example.org",
        "https://bot.example.org?token=secret",
    ] {
        assert!(Settings {
            event_source: EventSource::Webhook,
            webhook: Some(Webhook {
                origin: origin.into(),
                profile: "hook".into(),
                signing_profile: "signing".into(),
                register: false
            }),
            ..settings()
        }
        .validate()
        .is_err());
    }
    let selected = || Settings {
        context: None,
        event_source: EventSource::Webhook,
        webhook: Some(Webhook {
            origin: "https://bot.example.org".into(),
            profile: "hook".into(),
            signing_profile: "signing".into(),
            register: false,
        }),
        ..settings()
    };
    assert!(selected().validate().is_ok());
    assert!(Settings {
        context: None,
        event_source: EventSource::Poll,
        ..selected()
    }
    .validate()
    .is_err());
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("source.json");
    fs::write(&source, "{}").unwrap();
    let prepared = Prepared::preview(selected(), &source, directory.path()).unwrap();
    let review = prepared.review();
    let destination = prepared.destination.clone();
    assert!(prepared
        .apply(
            Path::new("missing"),
            "",
            &review,
            true,
            ("gitlab", "observation", Some(("hook", "not base64"))),
            CancellationToken::new()
        )
        .unwrap_err()
        .contains("base64"));
    assert!(!destination.exists());
}
