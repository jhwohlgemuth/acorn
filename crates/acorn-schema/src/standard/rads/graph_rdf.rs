//! Turtle serialization of the source-backed RAD graph projection.
use super::graph::ResearchGraph;
use acorn_core::prelude::{format, String, ToString, Vec};
use sha2::{Digest, Sha256};

pub(super) const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
const RDFS_LABEL: &str = "http://www.w3.org/2000/01/rdf-schema#label";

impl ResearchGraph {
    /// Serialize supported graph entities and edges as deterministic Turtle.
    ///
    /// The output is the N-Triples subset of Turtle. UI layout and source paths
    /// are omitted; this is not a lossless RAD serialization.
    pub fn to_turtle(&self) -> String {
        let node_lines = self.nodes.iter().flat_map(|node| {
            let id = opaque_id("graph", &[&node.id]);
            [
                format!("<{}> <{RDF_TYPE}> <urn:acorn:graph:class:{}> .", id, node.kind.as_ref()),
                format!("<{}> <{RDFS_LABEL}> \"{}\" .", id, escape_literal(&node.label)),
            ]
        });
        let edge_lines = self.edges.iter().map(|edge| {
            let source = opaque_id("graph", &[&edge.source]);
            let target = opaque_id("graph", &[&edge.target]);
            format!("<{source}> <urn:acorn:graph:predicate:{}> <{target}> .", edge.kind.as_ref())
        });
        let mut lines = node_lines.chain(edge_lines).collect::<Vec<_>>();
        lines.sort();
        lines.dedup();
        format!("{}\n", lines.join("\n"))
    }
}
pub(super) fn escape_literal(value: &str) -> String {
    value
        .chars()
        .map(|character| match character {
            | '\\' => "\\\\".into(),
            | '"' => "\\\"".into(),
            | '\n' => "\\n".into(),
            | '\r' => "\\r".into(),
            | '\t' => "\\t".into(),
            | character if character.is_control() => format!("\\u{:04X}", character as u32),
            | character => character.to_string(),
        })
        .collect()
}
pub(super) fn opaque_id(kind: &str, parts: &[&str]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    let hex = data_encoding::HEXLOWER.encode(&hash.finalize());
    format!("urn:acorn:{kind}:{hex}")
}

#[cfg(test)]
#[path = "tests/graph_rdf.rs"]
mod tests;
