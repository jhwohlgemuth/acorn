use super::*;

const MISSION: &str = "maps river levels to warn towns about floods";

fn activity(sections: Option<Sections>) -> ResearchActivity {
    ResearchActivity {
        sections,
        title: "River Draft".to_string(),
        ..ResearchActivity::default()
    }
}
fn proposal(path: &str, values: &[&str]) -> Proposal {
    Proposal {
        confidence: "quoted".to_string(),
        excerpt: None,
        path: path.to_string(),
        values: values.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn test_accepted_text_fills_only_empty_fields() {
    let accepted = [
        proposal("sections.mission", &[MISSION]),
        proposal("sections.impact", &["Fewer floods", "Safer towns"]),
    ];
    for format in [MimeType::Json, MimeType::Yaml] {
        let content = activity(None).encode(&format).unwrap();
        let filled = Proposal::accept_all(&accepted, &content, &format).unwrap();
        let sections = ResearchActivity::decode(&filled, &format).unwrap().sections.unwrap();
        assert_eq!(sections.mission, MISSION);
        assert_eq!(sections.impact, ["Fewer floods", "Safer towns"]);
        assert!(sections.challenge.is_empty() && sections.approach.is_empty());
        let again = Proposal::accept_all(&accepted, &filled, &format);
        assert_eq!(again.unwrap_err(), "sections.mission already has a value");
    }
    let content = activity(None).encode(&MimeType::Json).unwrap();
    let refused = |path: &str| Proposal::accept_all(&[proposal(path, &["text"])], &content, &MimeType::Json).unwrap_err();
    assert_eq!(refused("title"), "title already has a value");
    assert_eq!(refused("meta.pid"), "meta.pid cannot take a proposal");
    assert!(Proposal::accept_all(&[], "{", &MimeType::Json).is_err());
}
#[test]
fn test_review_lists_each_part_and_its_proposals() {
    let review = Review::from(json!({
        "assistance": {"answered": {
            "proposals": [{"path": "sections.mission", "values": [MISSION], "confidence": "supported", "excerpt": "The team maps rivers."}],
            "rejected": [{"path": "title", "reason": "title proposal is not supported by the source document"}]
        }},
        "nextActions": ["review-proposals", "unknown"],
        "report": {
            "decisions": [{"field": "meta.technology[0]", "reason": "technology vocabulary unmatched", "candidates": []}],
            "invalid": [],
            "steps": [
                {"capability": "vocabulary", "changed": ["meta.technology"], "conflicts": [], "failures": []},
                {"capability": "ror", "changed": [], "conflicts": ["ROR differs"], "failures": ["service is down"]}
            ],
            "unresolved": [{"path": "sections.mission", "reason": "missing"}, {"path": "meta.technology[0]", "reason": "ambiguous"}]
        }
    }));
    let expected = [
        ("Added or changed", "vocabulary: meta.technology"),
        ("Conflicts, with your values kept", "ror: ROR differs"),
        ("Failed lookups", "ror: service is down"),
        ("Fields with several candidates", "meta.technology[0]: technology vocabulary unmatched"),
        ("Still empty", "sections.mission"),
        ("Model", "Dropped a proposal: title proposal is not supported by the source document"),
        ("Next steps", "Accept or decline the proposals"),
    ];
    assert_eq!(review.sections(), expected.map(|(title, entry)| (title, vec![entry.to_string()])));
    let proposals = review.proposals();
    assert_eq!(proposals.len(), 1);
    assert!(proposals.iter().all(|proposal| proposal.basis() == "Paraphrased from the evidence"));
    let unavailable = Review::from(json!({"assistance": {"unavailable": {"request": "provider failed"}}}));
    assert_eq!(unavailable.sections(), [("Model", vec!["No usable answer: provider failed".to_string()])]);
    assert!(Review::from(json!({"assistance": "not-requested"})).sections().is_empty());
    assert!(Review::default().proposals().is_empty());
}
