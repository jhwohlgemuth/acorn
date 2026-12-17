use super::*;
use alloc::sync::Arc;
use core::sync::atomic::{AtomicUsize, Ordering};
use serde_json::{json, Value};

fn request() -> InferenceRequest {
    InferenceRequest {
        content: "Soil carbon mapping. We collect cores.".to_owned(),
        fields: vec![
            RequestedField { path: "title".to_owned() },
            RequestedField {
                path: "sections.approach".to_owned(),
            },
        ],
        limits: InferenceLimits {
            max_response_bytes: 4096,
            timeout_millis: 1000,
        },
        parameters: InferenceParameters {
            max_output_tokens: 512,
            seed: Some(7),
            temperature_milli: 0,
        },
        prompt: PromptRevision {
            revision: "1".to_owned(),
            template: "gather-fields".to_owned(),
        },
        provider: ProviderIdentity {
            model: "fixture-model".to_owned(),
            provider: "fixture".to_owned(),
            revision: Some("2026-12-01".to_owned()),
        },
        source: SourceProvenance {
            content_sha256: "a".repeat(64),
            final_uri: "https://example.org/page".to_owned(),
            retrieved_at: "2026-12-17T00:00:00Z".parse().unwrap(),
            uri: "https://example.org/start".to_owned(),
        },
        version: INFERENCE_CONTRACT_VERSION,
    }
}
fn response(request: &InferenceRequest) -> Value {
    json!({
        "version": 1,
        "requestFingerprint": request.fingerprint(),
        "provider": {"provider": "fixture", "model": "fixture-model", "revision": "2026-12-01"},
        "proposals": [
            {"path": "title", "values": ["Soil carbon mapping"], "evidence": "Soil carbon mapping."},
            {"path": "sections.approach", "values": ["Collect cores", "Model uptake"]}
        ]
    })
}
fn with(mut value: Value, pointer: &str, replacement: Value) -> String {
    *value.pointer_mut(pointer).unwrap() = replacement;
    value.to_string()
}
#[derive(Clone)]
enum Fake {
    Answer(String),
    Fail,
    Hang,
}
struct FakeTransport {
    behavior: Fake,
    calls: Arc<AtomicUsize>,
}
#[async_trait]
impl InferenceTransport for FakeTransport {
    async fn send(&self, request: String) -> Result<String, Report> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        assert!(InferenceRequest::parse(&request).is_ok());
        match &self.behavior {
            | Fake::Answer(answer) => Ok(answer.clone()),
            | Fake::Fail => Err(eyre!("upstream said: secret token abc")),
            | Fake::Hang => core::future::pending().await,
        }
    }
}
fn adapter(behavior: Fake) -> (ProviderAdapter<FakeTransport>, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let capability = InferenceCapability {
        fields: [Field::Title, Field::Approach].into_iter().collect(),
        max_content_bytes: 1024,
    };
    let transport = FakeTransport {
        behavior,
        calls: Arc::clone(&calls),
    };
    (ProviderAdapter::new(request().provider, capability, transport), calls)
}
async fn never() {
    core::future::pending::<()>().await
}

#[tokio::test]
async fn test_adapter_accepts_matching_proposals() {
    let (adapter, calls) = adapter(Fake::Answer(response(&request()).to_string()));
    let accepted = adapter.infer(&request(), never()).await.unwrap();
    assert_eq!(accepted.proposed_fields(), [Field::Title, Field::Approach]);
    assert_eq!(adapter.identity(), &request().provider);
    assert!(adapter.capability().fields.contains(&Field::Title));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
#[tokio::test]
async fn test_adapter_cancellation_and_timeout() {
    let (hanging, _) = adapter(Fake::Hang);
    assert_eq!(hanging.infer(&request(), async {}).await.unwrap_err(), InferenceError::Cancelled);
    let quick = InferenceRequest {
        limits: InferenceLimits {
            timeout_millis: 20,
            ..request().limits
        },
        ..request()
    };
    assert_eq!(hanging.infer(&quick, never()).await.unwrap_err(), InferenceError::TimedOut);
}
#[tokio::test]
async fn test_adapter_rejects_unsupported_requests_without_calling_transport() {
    let (adapter, calls) = adapter(Fake::Answer(String::new()));
    let other_model = InferenceRequest {
        provider: ProviderIdentity {
            model: "other".to_owned(),
            ..request().provider
        },
        ..request()
    };
    let other_field = InferenceRequest {
        fields: vec![RequestedField { path: "subtitle".to_owned() }],
        ..request()
    };
    let large = InferenceRequest {
        content: "x".repeat(2048),
        ..request()
    };
    for candidate in [other_model, other_field, large] {
        assert_eq!(adapter.infer(&candidate, never()).await.unwrap_err(), InferenceError::Unsupported);
    }
    let invalid = InferenceRequest { version: 9, ..request() };
    assert_eq!(adapter.infer(&invalid, never()).await.unwrap_err(), InferenceError::InvalidRequest);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
#[tokio::test]
async fn test_adapter_redacts_provider_malformed_oversized_and_refusal_diagnostics() {
    let refusal = json!({
        "version": 1,
        "requestFingerprint": request().fingerprint(),
        "provider": {"provider": "fixture", "model": "fixture-model", "revision": "2026-12-01"},
        "refusal": "secret reason"
    });
    let cases = [
        (Fake::Fail, InferenceError::Provider),
        (Fake::Answer("{\"secret\": true}".to_owned()), InferenceError::Malformed),
        (Fake::Answer(format!("\"{}\"", "secret ".repeat(1000))), InferenceError::Oversized),
        (
            Fake::Answer(refusal.to_string()),
            InferenceError::Refused(Untrusted::new("secret reason")),
        ),
    ];
    for (behavior, expected) in cases {
        let (adapter, _) = adapter(behavior);
        let error = adapter.infer(&request(), never()).await.unwrap_err();
        assert!(!error.to_string().contains("secret"), "{error}");
        assert_eq!(error, expected);
    }
}
#[test]
fn test_fingerprint_changes_with_every_input_and_is_stable() {
    let base = request();
    assert_eq!(base.fingerprint(), request().fingerprint());
    assert_eq!(base.fingerprint().len(), 64);
    let variants: Vec<InferenceRequest> = vec![
        InferenceRequest {
            content: "Other".to_owned(),
            ..request()
        },
        InferenceRequest {
            fields: vec![RequestedField { path: "title".to_owned() }],
            ..request()
        },
        InferenceRequest {
            limits: InferenceLimits {
                timeout_millis: 2000,
                ..request().limits
            },
            ..request()
        },
        InferenceRequest {
            parameters: InferenceParameters {
                seed: None,
                ..request().parameters
            },
            ..request()
        },
        InferenceRequest {
            prompt: PromptRevision {
                revision: "2".to_owned(),
                ..request().prompt
            },
            ..request()
        },
        InferenceRequest {
            provider: ProviderIdentity {
                revision: None,
                ..request().provider
            },
            ..request()
        },
        InferenceRequest {
            source: SourceProvenance {
                content_sha256: "b".repeat(64),
                ..request().source
            },
            ..request()
        },
    ];
    let fingerprints = variants
        .iter()
        .map(InferenceRequest::fingerprint)
        .chain([base.fingerprint()])
        .collect::<BTreeSet<_>>();
    assert_eq!(fingerprints.len(), variants.len() + 1);
}
#[test]
fn test_request_limits_and_fields_are_checked() {
    assert!(request().checked().is_ok());
    let invalid = [
        InferenceRequest { version: 2, ..request() },
        InferenceRequest {
            content: String::new(),
            ..request()
        },
        InferenceRequest {
            content: "x".repeat(MAX_INFERENCE_CONTENT_BYTES + 1),
            ..request()
        },
        InferenceRequest {
            fields: Vec::new(),
            ..request()
        },
        InferenceRequest {
            fields: vec![RequestedField {
                path: "meta.archive".to_owned(),
            }],
            ..request()
        },
        InferenceRequest {
            fields: vec![RequestedField { path: "title".to_owned() }, RequestedField { path: "title".to_owned() }],
            ..request()
        },
        InferenceRequest {
            limits: InferenceLimits {
                max_response_bytes: MAX_INFERENCE_RESPONSE_BYTES + 1,
                ..request().limits
            },
            ..request()
        },
        InferenceRequest {
            limits: InferenceLimits {
                timeout_millis: 0,
                ..request().limits
            },
            ..request()
        },
        InferenceRequest {
            parameters: InferenceParameters {
                temperature_milli: 2001,
                ..request().parameters
            },
            ..request()
        },
        InferenceRequest {
            source: SourceProvenance {
                content_sha256: "A".repeat(64),
                ..request().source
            },
            ..request()
        },
    ];
    for (index, candidate) in invalid.into_iter().enumerate() {
        assert!(candidate.checked().is_err(), "case {index}");
    }
}
#[test]
fn test_request_round_trips_and_rejects_unknown_fields() {
    let json = serde_json::to_string(&request()).unwrap();
    assert!(json.contains("\"retrievedAt\":\"2026-12-17T00:00:00Z\""));
    assert_eq!(InferenceRequest::parse(&json).unwrap(), request());
    let mut value: Value = serde_json::from_str(&json).unwrap();
    value.as_object_mut().unwrap().insert("apiKey".to_owned(), json!("secret"));
    let error = InferenceRequest::parse(&value.to_string()).unwrap_err();
    assert!(!error.to_string().contains("secret"));
    let nested = with(
        serde_json::from_str(&json).unwrap(),
        "/limits",
        json!({"maxResponseBytes": 1, "timeoutMillis": 1, "extra": 1}),
    );
    assert!(InferenceRequest::parse(&nested).is_err());
}
#[test]
fn test_response_must_match_its_request() {
    let request = request();
    let valid = response(&request);
    let parsed = InferenceResponse::parse(&valid.to_string(), &request).unwrap();
    assert_eq!(parsed.proposals.len(), 2);
    assert!(parsed.refusal.is_none());
    let refusal = json!({
        "version": 1,
        "requestFingerprint": request.fingerprint(),
        "provider": {"provider": "fixture", "model": "fixture-model", "revision": "2026-12-01"},
        "refusal": "cannot answer"
    });
    assert!(InferenceResponse::parse(&refusal.to_string(), &request).unwrap().refusal.is_some());
    let invalid = [
        with(valid.clone(), "/version", json!(2)),
        with(valid.clone(), "/requestFingerprint", json!("0".repeat(64))),
        with(valid.clone(), "/provider/model", json!("other-model")),
        with(valid.clone(), "/proposals/0/path", json!("subtitle")),
        with(valid.clone(), "/proposals/0/path", json!("meta.archive")),
        with(valid.clone(), "/proposals/1/path", json!("title")),
        with(valid.clone(), "/proposals/0/values", json!(["One", "Two"])),
        with(valid.clone(), "/proposals/0/values", json!([])),
        with(valid.clone(), "/proposals/0/values", json!(["x".repeat(MAX_PROPOSAL_VALUE_BYTES + 1)])),
        with(valid.clone(), "/proposals", json!([])),
        with(refusal.clone(), "/refusal", json!(null)),
        with(valid.clone(), "/proposals/0/values/0", json!(42)),
        format!("{{\"leaked\": \"secret\", {}", &valid.to_string()[1..]),
        "not json".to_owned(),
    ];
    for (index, candidate) in invalid.iter().enumerate() {
        let error = InferenceResponse::parse(candidate, &request).unwrap_err();
        assert!(!error.to_string().contains("secret"), "case {index}: {error}");
    }
    let mut both = valid.clone();
    both.as_object_mut().unwrap().insert("refusal".to_owned(), json!("no"));
    assert!(InferenceResponse::parse(&both.to_string(), &request).is_err());
}
#[test]
fn test_response_size_limit_precedes_parsing() {
    let request = InferenceRequest {
        limits: InferenceLimits {
            max_response_bytes: 16,
            ..request().limits
        },
        ..request()
    };
    let error = InferenceResponse::parse(&response(&request).to_string(), &request).unwrap_err();
    assert!(error.to_string().contains("exceeds 16 bytes"));
}
