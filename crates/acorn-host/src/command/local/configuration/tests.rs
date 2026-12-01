use super::*;

#[test]
fn test_configuration_refuses_unsupported_format_and_oversize_text() {
    let request = Request {
        content: "{}".into(),
        format: MimeType::Markdown,
    };
    assert!(request.validate().is_err());
    let request = Request {
        content: "x".repeat(256 * 1024 + 1),
        format: MimeType::Json,
    };
    assert!(request.validate().is_err());
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; runs only offline private-copy formatting"]
fn test_real_configuration_preview_preserves_source_and_is_idempotent() {
    let companion = std::path::PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    for (format, content) in [
        (MimeType::Json, "{   }"),
        (MimeType::Jsonc, "{/*keep*/}"),
        (MimeType::Yaml, "options: {}\n"),
        (MimeType::Ron, "{   }"),
    ] {
        let request = Request {
            content: content.into(),
            format: format.clone(),
        };
        let value = run(&companion, &digest, &request, CancellationToken::new()).unwrap();
        assert_eq!(request.content, content);
        let formatted = value.get("content").and_then(Value::as_str).unwrap().to_string();
        assert!(!formatted.is_empty());
        if format == MimeType::Jsonc {
            assert!(formatted.contains("/*keep*/"));
        }
        let repeated = run(
            &companion,
            &digest,
            &Request {
                content: formatted.clone(),
                format,
            },
            CancellationToken::new(),
        )
        .unwrap();
        assert_eq!(repeated.get("content").and_then(Value::as_str), Some(formatted.as_str()));
        assert_eq!(repeated.get("changed").and_then(Value::as_bool), Some(false));
    }
    let invalid = Request {
        content: "{\"unknown\":true}".into(),
        format: MimeType::Json,
    };
    assert!(run(&companion, &digest, &invalid, CancellationToken::new()).is_err());
}
