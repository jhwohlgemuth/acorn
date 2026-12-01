use super::*;
use alloc::collections::BTreeMap;
use core::cell::RefCell;

#[derive(Default)]
struct MemoryStore(RefCell<BTreeMap<String, SecretString>>);
struct UnavailableStore;
impl Store for MemoryStore {
    fn delete(&self, handle: &str) -> Result<(), String> {
        self.0.borrow_mut().remove(handle);
        Ok(())
    }
    fn load(&self, handle: &str) -> Result<Option<SecretString>, String> {
        Ok(self.0.borrow().get(handle).cloned())
    }
    fn save(&self, handle: &str, secret: &SecretString) -> Result<(), String> {
        self.0.borrow_mut().insert(handle.into(), secret.clone());
        Ok(())
    }
}
impl Store for UnavailableStore {
    fn delete(&self, _: &str) -> Result<(), String> {
        Err(STORE_ERROR.into())
    }
    fn load(&self, _: &str) -> Result<Option<SecretString>, String> {
        Err(STORE_ERROR.into())
    }
    fn save(&self, _: &str, _: &SecretString) -> Result<(), String> {
        Err(STORE_ERROR.into())
    }
}
fn request(scope: Scope, secret: &str) -> SaveRequest {
    SaveRequest {
        consent: true,
        scope,
        secret: secret.to_string().into(),
    }
}
fn scope() -> Scope {
    Scope {
        kind: Kind::Github,
        origin: "https://github.com".into(),
        profile: "default".into(),
    }
}

#[test]
fn test_callback_url_storage_requires_matching_https_origin() {
    let scope = Scope {
        kind: Kind::Callback,
        origin: "https://callback.example".into(),
        profile: "default".into(),
    };
    assert!(request(scope.clone(), "https://callback.example/hook?sig=synthetic-secret")
        .validate()
        .is_ok());
    for secret in ["token-only", "https://other.example/hook", "http://callback.example/hook"] {
        assert!(request(scope.clone(), secret).validate().is_err());
    }
    assert!(Scope {
        origin: "http://localhost:8080".into(),
        ..scope
    }
    .normalized()
    .is_err());
}
#[test]
fn test_consent_bounds_and_forged_scope() {
    let store = MemoryStore::default();
    let mut value = request(scope(), "synthetic-secret");
    value.consent = false;
    assert!(save(&store, value).is_err());
    for secret in ["".to_string(), "x".repeat(8193), "line\nbreak".into()] {
        assert!(save(&store, request(scope(), &secret)).is_err());
    }
    assert!(store.0.borrow().is_empty());
    assert!(serde_json::from_value::<Scope>(
        serde_json::json!({"kind":"github","origin":"https://github.com","profile":"default","handle":"forged"})
    )
    .is_err());
    assert!(serde_json::from_value::<SaveRequest>(serde_json::json!({"scope":scope(),"secret":"x","consent":true,"path":"forged"})).is_err());
}
#[test]
fn test_generation_is_scoped_private_and_preserves_existing_secret() {
    let store = MemoryStore::default();
    let scope = Scope {
        kind: Kind::Endpoint,
        origin: "http://127.0.0.1:8001".into(),
        profile: "generated".into(),
    };
    assert!(generate(&store, scope.clone(), false).is_err());
    assert!(store.0.borrow().is_empty());
    let result = generate(&store, scope.clone(), true).unwrap();
    let secret = load(&store, scope.clone()).unwrap();
    assert_eq!(secret.expose_secret().len(), 64);
    assert!(secret
        .expose_secret()
        .bytes()
        .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()));
    assert!(!serde_json::to_string(&result).unwrap().contains(secret.expose_secret()));
    assert!(generate(&store, scope.clone(), true).is_err());
    assert_eq!(load(&store, scope.clone()).unwrap().expose_secret(), secret.expose_secret());
    let next = Scope {
        profile: "another".into(),
        ..scope.clone()
    };
    generate(&store, next.clone(), true).unwrap();
    assert_ne!(load(&store, next).unwrap().expose_secret(), secret.expose_secret());
    assert!(generate(
        &store,
        Scope {
            kind: Kind::Gitlab,
            origin: "https://code.ornl.gov".into(),
            ..scope
        },
        true
    )
    .is_err());
}
#[test]
fn test_normalized_origin_and_scoped_isolation() {
    let store = MemoryStore::default();
    let saved = save(&store, request(scope(), "synthetic-secret")).unwrap();
    let mut normalized = scope();
    normalized.origin = "https://GITHUB.com:443/".into();
    assert_eq!(status(&store, normalized).unwrap().handle, saved.handle);
    for other in [
        Scope {
            kind: Kind::Gitlab,
            ..scope()
        },
        Scope {
            origin: "https://other.example".into(),
            ..scope()
        },
        Scope {
            profile: "other".into(),
            ..scope()
        },
    ] {
        assert!(!status(&store, other.clone()).unwrap().stored);
        delete(&store, other).unwrap();
        assert!(status(&store, scope()).unwrap().stored);
    }
}
#[test]
#[ignore = "requires an unlocked protected store; writes only a unique synthetic entry"]
fn test_real_protected_store_lifecycle() {
    if let Ok(profile) = std::env::var("ACORN_CREDENTIAL_RESTART_PROFILE") {
        let identity = Scope {
            profile,
            origin: "https://credential-test.invalid".into(),
            ..scope()
        };
        assert!(status(&NativeStore, identity).unwrap().stored);
    } else {
        let profile = format!(
            "test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        );
        let identity = Scope {
            profile,
            origin: "https://credential-test.invalid".into(),
            ..scope()
        };
        let store = NativeStore;
        assert!(!status(&store, identity.clone()).unwrap().stored);
        let first = save(&store, request(identity.clone(), "acorn-synthetic-test-only"));
        let reopened = acorn_cmd::CommandSpec::new(std::env::current_exe().unwrap())
            .args(["--exact", "credentials::tests::test_real_protected_store_lifecycle", "--ignored"])
            .env("ACORN_CREDENTIAL_RESTART_PROFILE", &identity.profile)
            .checked_execute(&acorn_cmd::ExecutionOptions::new().with_timeout(core::time::Duration::from_secs(15)));
        let replaced = save(&NativeStore, request(identity.clone(), "acorn-synthetic-replacement-only"));
        let deleted = delete(&NativeStore, identity.clone());
        assert!(first.unwrap().stored);
        assert!(reopened.is_ok(), "fresh process can reopen the protected entry");
        assert!(replaced.unwrap().stored);
        assert!(!deleted.unwrap().stored);
        assert!(!status(&NativeStore, identity).unwrap().stored);
    }
}
#[test]
#[ignore = "requires a machine or isolated container without a protected store"]
fn test_real_protected_store_unavailable() {
    let identity = Scope {
        origin: "https://credential-test.invalid".into(),
        profile: format!("unavailable-{}", std::process::id()),
        ..scope()
    };
    assert!(status(&NativeStore, identity.clone()).is_err());
    assert!(save(&NativeStore, request(identity.clone(), "synthetic-secret")).is_err());
    assert!(delete(&NativeStore, identity).is_err());
}
#[test]
fn test_redaction_replace_and_delete() {
    let store = MemoryStore::default();
    let value = request(scope(), "synthetic-secret");
    assert!(!format!("{value:?}").contains("synthetic-secret"));
    let saved = save(&store, value).unwrap();
    assert!(!serde_json::to_string(&saved).unwrap().contains("synthetic-secret"));
    let replacement = save(&store, request(scope(), "replacement-secret")).unwrap();
    assert_eq!(replacement.handle, saved.handle);
    assert_eq!(store.load(&saved.handle).unwrap().unwrap().expose_secret(), "replacement-secret");
    assert!(!delete(&store, scope()).unwrap().stored);
    assert!(!status(&store, scope()).unwrap().stored);
    assert!(delete(&store, scope()).is_ok());
}
#[test]
fn test_rejects_ambiguous_or_insecure_origins() {
    for origin in [
        "http://github.com",
        "http://localhost",
        "https://user:token@example.org",
        "https://example.org/path",
        "https://example.org/?token=secret",
        "https://example.org/#fragment",
        "file:///tmp/file",
    ] {
        assert!(
            Scope {
                origin: origin.into(),
                ..scope()
            }
            .normalized()
            .is_err(),
            "{origin}"
        );
    }
    assert!(Scope {
        kind: Kind::Daemon,
        origin: "http://127.0.0.1:8080".into(),
        ..scope()
    }
    .normalized()
    .is_ok());
    assert!(Scope {
        kind: Kind::Endpoint,
        origin: "http://[::1]:11434".into(),
        ..scope()
    }
    .normalized()
    .is_ok());
    assert!(Scope {
        kind: Kind::Endpoint,
        origin: "http://localhost.example.org".into(),
        ..scope()
    }
    .normalized()
    .is_err());
}
#[test]
fn test_unavailable_store_never_reports_success() {
    assert!(status(&UnavailableStore, scope()).is_err());
    assert!(save(&UnavailableStore, request(scope(), "synthetic-secret")).is_err());
    assert!(delete(&UnavailableStore, scope()).is_err());
}
