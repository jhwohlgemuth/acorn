use super::*;
use crate::hardware::Resource;
use crate::infrastructure::ComputeEnvironment;
use crate::standard::rads::ResearchActivity;
use serde_json::json;
use std::path::PathBuf;

const COMPUTATION_ID: &str = "00000000-0000-4000-8000-000000000001";
const PREPARE_ID: &str = "00000000-0000-4000-8000-000000000002";
const PROBLEM_ID: &str = "00000000-0000-4000-8000-000000000003";
const PROFILE_ID: &str = "00000000-0000-4000-8000-000000000004";
const SAMPLE_ID: &str = "00000000-0000-4000-8000-000000000005";

fn big_o_fixture(name: &str) -> ResearchActivity {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/data/big_o")
        .join(name)
        .join("index.json");
    let content = std::fs::read_to_string(&path).expect("Big-O RAD fixture should exist");
    eserde::json::from_str(&content).expect("Big-O RAD fixture should deserialize")
}

#[test]
fn test_big_o_bound_schema_advertises_closed_bounded_alternatives() {
    let schema = serde_json::to_value(schemars::schema_for!(ComplexityBound)).expect("serialize complexity-bound schema");
    for (index, resource) in ["space", "time"].into_iter().enumerate() {
        let alternative = schema
            .pointer(&format!("/oneOf/{index}"))
            .expect("complexity-bound alternative should exist");
        assert_eq!(alternative.get("additionalProperties"), Some(&json!(false)), "{resource} alternative");
        assert_eq!(alternative.pointer(&format!("/properties/{resource}/maxLength")), Some(&json!(256)));
    }
}
#[test]
fn test_big_o_complete_fixtures_preserve_nested_validation_and_notation() {
    let valid = big_o_fixture("valid");
    valid.validate().expect("valid Big-O fixture should validate without unrelated issues");
    let canonical = serde_json::to_value(valid).expect("serialize valid Big-O fixture");
    for (pointer, notation) in [
        ("/aspect/computation/0/stages/0/complexity/bounds/0/time", "O(n log n)"),
        ("/aspect/computation/0/stages/0/complexity/bounds/1/space", "O(n)"),
        ("/aspect/computation/0/stages/1/complexity/bounds/time", "O(n^2)"),
        ("/aspect/computation/0/stages/2/complexity/bounds/time", "O(P*B+2*log(B)*t*H^2/e)"),
    ] {
        assert_eq!(canonical.pointer(pointer), Some(&json!(notation)), "notation at {pointer}");
    }
    for (fixture, code, message) in [
        (
            "invalid-syntax",
            "syntax",
            "Invalid complexity expression: unexpected token in Big-O expression at byte 4",
        ),
        ("invalid-reference", "reference", "Complexity variable `n` is not defined"),
    ] {
        let report = big_o_fixture(fixture)
            .validate()
            .expect_err("invalid Big-O fixture should report one intended issue");
        let issues = report.iter().collect::<Vec<_>>();
        assert_eq!(issues.len(), 1, "{fixture} should have no unrelated validation issues: {issues:?}");
        let issue = issues.first().expect("one Big-O validation issue should exist");
        assert_eq!(issue.path, "aspect.computation[0].stages[0].complexity.bounds[0]", "{fixture}");
        assert_eq!(issue.error.code, code, "{fixture}");
        assert_eq!(issue.error.message.as_deref(), Some(message), "{fixture}");
    }
}
#[test]
fn test_complexity_bounds_round_trip_and_validate() {
    let value = json!({
        "case": "worst",
        "bounds": [{"time": "O(n log n)"}, {"space": "O(n)"}],
        "variables": {"n": "number of records"}
    });
    let complexity: AlgorithmComplexity = serde_json::from_value(value.clone()).expect("parse complexity");
    complexity.validate().expect("validate complexity");
    assert_eq!(serde_json::to_value(complexity).expect("serialize complexity"), value);

    let without_variables: AlgorithmComplexity =
        serde_json::from_value(json!({"bounds": {"time": "O(n)"}})).expect("parse complexity without variables");
    without_variables.validate().expect("allow omitted variables map");
}
#[test]
fn test_complexity_log_prefixed_variable_references() {
    for (notation, variables) in [
        ("O(log_count)", json!({"log_count": "count"})),
        ("O(n*log_count)", json!({"n": "input size", "log_count": "count"})),
        ("O(log_log_a(n))", json!({"n": "input size", "log_a": "logarithm base"})),
    ] {
        let complexity: AlgorithmComplexity = serde_json::from_value(json!({
            "bounds": {"time": notation},
            "variables": variables
        }))
        .expect("parse complexity");
        complexity.validate().expect("preserve declared symbol names");
    }
    let complexity: AlgorithmComplexity = serde_json::from_value(json!({
        "bounds": {"time": "O(log_log_a(n))"},
        "variables": {"n": "input size", "a": "different base"}
    }))
    .expect("parse complexity");
    let report = complexity.validate().expect_err("actual base is undeclared");
    let issues = report.iter().collect::<Vec<_>>();
    assert_eq!(issues.len(), 1);
    let issue = issues.first().expect("base reference issue");
    assert_eq!(issue.path, "bounds[0]");
    assert_eq!(issue.error.code, "reference");
    assert!(issue.error.message.as_deref().is_some_and(|message| message.contains("`log_a`")));
}
#[test]
fn test_complexity_validation_rejects_notation_references_empty_and_duplicates() {
    let complexity: AlgorithmComplexity = serde_json::from_value(json!({
        "bounds": [
            {"time": "O(n - m)"},
            {"space": "O(n)"},
            {"time": ""}
        ],
        "variables": {"m": "number of batches"}
    }))
    .expect("parse invalid complexity");
    let report = complexity.validate().expect_err("reject invalid complexity");
    let issues: Vec<_> = report.iter().map(|issue| (issue.path.as_str(), issue.error.code.as_str())).collect();
    assert_eq!(
        issues,
        [
            ("bounds[0]", "syntax"),
            ("bounds[1]", "reference"),
            ("bounds[2]", "nonempty"),
            ("bounds[2]", "duplicate")
        ]
    );
}
#[test]
fn test_duplicate_stages_and_profiles_are_rejected() {
    let computation: Computation = serde_json::from_value(json!({
        "identifier": COMPUTATION_ID,
        "stages": [
            {"identifier": PREPARE_ID, "operation": "classical"},
            {"identifier": PREPARE_ID, "operation": "classical"}
        ],
        "profiles": [
            {"identifier": PROFILE_ID, "environment": "lab", "stages": [
                {"stage": PREPARE_ID, "platform": "host"},
                {"stage": PREPARE_ID, "platform": "host"}
            ]},
            {"identifier": PROFILE_ID, "environment": "lab", "stages": {"stage": PREPARE_ID, "platform": "host"}}
        ]
    }))
    .expect("parse duplicate references");
    let report = computation.validate().expect_err("reject duplicate references");
    let paths: Vec<_> = report.iter().map(|issue| issue.path.as_str()).collect();
    assert!(paths.contains(&"stages[1].identifier"));
    assert!(paths.contains(&"profiles[0].stages[1].stage"));
    assert!(paths.contains(&"profiles[1].identifier"));
}
#[test]
fn test_hybrid_computation_round_trip_and_validation() {
    let value = json!({
        "identifier": COMPUTATION_ID,
        "stages": [
            {"identifier": PREPARE_ID, "operation": "classical", "outputs": {"name": PROBLEM_ID, "data": {"Synthetic": {"modality": "text"}}}},
            {"identifier": SAMPLE_ID, "operation": {"quantum": {"circuit": {"logicalQubits": 8, "logicalDepth": 12, "gateBasis": "Clifford+T"}}}, "dependsOn": [PREPARE_ID], "inputs": {"name": PROBLEM_ID, "data": {"Synthetic": {"modality": "text"}}}}
        ],
        "profiles": {"identifier": PROFILE_ID, "environment": "lab", "stages": [
            {"stage": PREPARE_ID, "platform": "host", "duration": 2},
            {"stage": SAMPLE_ID, "platform": "qpu", "duration": 1, "repetitions": 100, "compiledCircuit": {"depth": 40, "physicalQubits": 24, "gateBasis": "native"}}
        ], "impedance": {"kind": "inputTransfer", "basis": "measured", "scope": "workload", "stage": SAMPLE_ID, "port": PROBLEM_ID, "duration": 60000, "volume": "1MB", "bandwidth": "16KB", "latency": 0}, "observedEndToEnd": 60003}
    });
    let computation: Computation = serde_json::from_value(value.clone()).expect("valid computation JSON");
    computation.validate().expect("valid computation");
    let serialized = serde_json::to_value(&computation).expect("serialize computation");
    assert_eq!(serialized.pointer("/stages/1/operation/quantum/circuit/logicalDepth"), Some(&json!(12)));
    assert_eq!(serialized.pointer("/profiles/impedance/duration"), Some(&json!(60000)));
    assert_eq!(serialized.pointer("/profiles/impedance/volume"), Some(&json!("1MB")));
    assert_eq!(serialized.pointer("/profiles/impedance/bandwidth"), Some(&json!("16KB")));
    let environment: ComputeEnvironment = serde_json::from_value(json!({
        "identifier": "lab", "name": "Lab", "platforms": [
            {"identifier": "host", "name": "Host", "resources": "CPU"},
            {"identifier": "qpu", "name": "QPU", "resources": "Quantum"}
        ]
    }))
    .expect("parse compute environment");
    let activity = ResearchActivity {
        meta: crate::standard::rads::ResearchActivityMetadata {
            infrastructure: Some(vec![environment].into()),
            ..Default::default()
        },
        aspect: Some(
            crate::standard::rads::aspect::AspectFramework::init()
                .computation(vec![computation])
                .build(),
        ),
        ..Default::default()
    };
    assert!(activity.validate().is_ok());
}
#[test]
fn test_invalid_dependencies_and_profile_references_are_rejected() {
    let value = json!({
        "identifier": "invalid",
        "stages": [{"identifier": "first", "operation": "classical", "dependsOn": ["later"]}, {"identifier": "later", "operation": "classical"}],
        "profiles": {"identifier": "run", "environment": "missing", "stages": {"stage": "unknown", "platform": "missing"},
            "impedance": {"kind": "inputTransfer", "basis": "estimated", "scope": "workload", "stage": "first", "port": "unknown"}}
    });
    let computation: Computation = serde_json::from_value(value.clone()).expect("parse invalid references");
    let report = computation.validate().expect_err("invalid stage references");
    assert!(report.to_string().contains("dependsOn"));
    assert!(report.to_string().contains("stage"));
    assert!(report.to_string().contains("port"));
    let activity = ResearchActivity {
        aspect: Some(
            crate::standard::rads::aspect::AspectFramework::init()
                .computation(vec![computation])
                .build(),
        ),
        ..Default::default()
    };
    let report = activity.validate().expect_err("missing environment");
    assert!(report.to_string().contains("environment"));
}
#[test]
fn test_quantum_hardware_dimensions_are_independent() {
    let value = json!({"Quantum": {
        "model": "Heron", "technology": "superconducting", "qubits": [
            {"type": "physical", "count": 133}, {"type": "logical", "count": 2}
        ], "fault_tolerance": {
            "code": "surface", "logicalQubitCapacity": 2, "logicalGateSet": [],
            "logicalErrorRates": [], "logicalCycleTime": 1,
            "physicalQubitsPerLogicalQubit": 50.0
        }
    }});
    let resource: Resource = serde_json::from_value(value).expect("parse quantum hardware");
    let serialized = serde_json::to_value(resource).expect("serialize quantum hardware");
    assert_eq!(serialized.pointer("/Quantum/technology"), Some(&json!("superconducting")));
    assert_eq!(serialized.pointer("/Quantum/qubits/0/count"), Some(&json!(133)));
    assert_eq!(serialized.pointer("/Quantum/qubits/1/count"), Some(&json!(2)));
    assert_eq!(serialized.pointer("/Quantum/fault_tolerance/code"), Some(&json!("surface")));
    assert_eq!(serialized.pointer("/Quantum/fault_tolerance/logicalCycleTime"), Some(&json!(1)));
    assert_eq!(
        serialized.pointer("/Quantum/fault_tolerance/physicalQubitsPerLogicalQubit"),
        Some(&json!(50.0))
    );
}
#[test]
fn test_zero_bandwidth_is_rejected() {
    let cost: ImpedanceCost = serde_json::from_value(json!({
        "kind": "inputTransfer", "basis": "estimated", "scope": "invocation", "bandwidth": "0KB"
    }))
    .expect("parse cost");
    let report = cost.validate().expect_err("reject zero bandwidth");
    assert!(report.to_string().contains("bandwidth"));
}
