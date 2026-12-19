use super::project;
use acorn_schema::standard::rads::graph::GraphNodeKind;
use acorn_web::session::{SuppliedFile, Workspace, WorkspaceBucket, WorkspaceSource};
use serde_json::{json, Value};

fn source(project: &str) -> WorkspaceSource {
    WorkspaceSource {
        kind: "gitlab".into(),
        host: "example.org".into(),
        project: project.into(),
        path: "research".into(),
        revision: "abc123".into(),
    }
}
fn workspace(paths: &[&str]) -> Workspace {
    let content = include_str!("../../../../tests/fixtures/analyzer/fair/metadata-minimal-rad.json");
    let value: Value = serde_json::from_str(content).unwrap();
    Workspace {
        files: paths
            .iter()
            .map(|path| SuppliedFile {
                path: (*path).into(),
                content: content.into(),
            })
            .collect(),
        validations: paths.iter().map(|path| ((*path).into(), json!({"valid":true,"value":value}))).collect(),
        ..Workspace::default()
    }
}

#[test]
fn test_projection_keeps_legacy_provenance() {
    let workspace = Workspace {
        source: Some(source("legacy")),
        ..workspace(&["project.json"])
    };
    let graph = project(&workspace).unwrap();
    let projects: Vec<_> = graph.nodes.iter().filter(|node| node.kind == GraphNodeKind::Project).collect();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects.first().unwrap().source, "gitlab:example.org:legacy:research:abc123");
    assert_eq!(projects.first().unwrap().path, "project.json");
}
#[test]
fn test_projection_resolves_each_bucket_and_local_file() {
    let workspace = Workspace {
        buckets: ["first", "second"]
            .into_iter()
            .map(|name| {
                (
                    name.into(),
                    WorkspaceBucket {
                        source: source(name),
                        reference: "main".into(),
                        file: false,
                        storage: Default::default(),
                        manifest: Default::default(),
                    },
                )
            })
            .collect(),
        ..workspace(&["first/project.json", "first/copy.json", "second/project.json", "local.json"])
    };
    let graph = project(&workspace).unwrap();
    let projects: Vec<_> = graph.nodes.iter().filter(|node| node.kind == GraphNodeKind::Project).collect();
    assert_eq!(projects.len(), 3);
    for (source, paths) in [
        ("gitlab:example.org:first:research:abc123", vec!["first/project.json", "first/copy.json"]),
        ("gitlab:example.org:second:research:abc123", vec!["second/project.json"]),
        ("local", vec!["local.json"]),
    ] {
        assert_eq!(projects.iter().filter(|node| node.source == source).count(), 1);
        for path in paths {
            assert!(graph
                .nodes
                .iter()
                .any(|node| node.kind == GraphNodeKind::Activity && node.source == source && node.path == path));
        }
    }
}
