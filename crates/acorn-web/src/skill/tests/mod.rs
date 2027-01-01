use super::balanced_split;
use super::guide::{SkillAgent, SkillRelease};
use crate::icon::IconName;
use acorn_schema::agent::Harness;
use acorn_web::util::constants::skills::{Guide, SKILLS, SKILL_AGENTS};
use alloc::collections::BTreeSet;

#[test]
fn test_balanced_split_gives_both_columns_about_the_same_height() {
    assert_eq!(balanced_split(&[]), 0);
    assert_eq!(balanced_split(&[5]), 1, "A single card is in the first column");
    assert_eq!(balanced_split(&[1, 1, 1]), 2);
    assert_eq!(balanced_split(&[1, 1, 1, 1, 1, 5]), 5);
    assert_eq!(balanced_split(&[9, 1, 1]), 1);
}
#[test]
fn test_claude_falls_back_to_token_replacement() {
    assert_eq!(Harness::ClaudeCode.prompt("Ask $acorn about this.", "acorn"), "Ask /acorn about this.");
}
#[test]
fn test_claude_keeps_topic() {
    assert_eq!(
        Harness::ClaudeCode.prompt("Use $praxis sort to order declarations in the changed scope.", "praxis"),
        "/praxis sort order declarations in the changed scope."
    );
}
#[test]
fn test_claude_moves_slash_command_to_start() {
    assert_eq!(
        Harness::ClaudeCode.prompt("Use $acorn to validate this research activity.", "acorn"),
        "/acorn validate this research activity."
    );
}
#[test]
fn test_codex_is_unchanged() {
    assert_eq!(
        Harness::Codex.prompt("Use $planning to review the portfolio.", "planning"),
        "Use $planning to review the portfolio."
    );
}
#[test]
fn test_contract_link_replaces_bare_address() {
    let linked = Guide::find("acorn")
        .contract
        .iter()
        .filter_map(|commitment| commitment.linked_detail())
        .map(|(before, label, url, _)| (before, label, url))
        .collect::<Vec<_>>();
    assert_eq!(linked, [("In the ", "ACORN web app", "https://www.jasonwohlgemuth.com/acorn/")]);
}
#[test]
fn test_copilot_moves_slash_command_to_start() {
    assert_eq!(
        Harness::Copilot.prompt("Use $planning to review the portfolio.", "planning"),
        "/planning review the portfolio."
    );
}
#[test]
fn test_every_contract_item_has_a_known_icon() {
    SKILLS.into_iter().map(|(id, _, _, _)| id).for_each(|skill| {
        Guide::find(skill).contract.iter().for_each(|commitment| {
            assert!(
                commitment.icon.parse::<IconName>().is_ok_and(|icon| icon != IconName::Unknown),
                "{skill}: {}",
                commitment.title
            );
        });
    });
}
#[test]
fn test_every_diagrams_topic_names_a_routed_reference() {
    let router = include_str!("../../../../../.agents/skills/diagrams/SKILL.md");
    Guide::find("diagrams")
        .topics
        .iter()
        .filter(|topic| !topic.name.is_empty())
        .for_each(|topic| {
            assert!(router.contains(&format!("references/{}.md", topic.name)), "{}", topic.name);
        });
}
#[test]
fn test_diagrams_and_proofs_spell_out_rule_codes() {
    let coded = |text: &str| {
        text.split(|character: char| !character.is_ascii_alphanumeric())
            .find(|word| word.len() > 1 && word.starts_with(['D', 'E', 'P', 'T', 'W']) && word[1..].bytes().all(|byte| byte.is_ascii_digit()))
            .map(str::to_owned)
    };
    SKILLS.into_iter().map(|(id, _, _, _)| id).for_each(|skill| {
        let guide = Guide::find(skill);
        let diagram = guide.diagram.iter().flat_map(|diagram| [diagram.caption, diagram.title]);
        let labels = guide
            .diagram
            .iter()
            .flat_map(|diagram| [diagram.landscape, diagram.portrait])
            .flat_map(|source| source.split('"').skip(1).step_by(2));
        let proofs = guide.proofs.iter().flat_map(|proofs| {
            proofs
                .claims
                .iter()
                .flat_map(|claim| [claim.detail, claim.name])
                .chain(proofs.limits.iter().copied())
        });
        diagram.chain(labels).chain(proofs).for_each(|text| {
            assert_eq!(coded(text), None, "{skill}: {text}");
        });
    });
}
#[test]
fn test_every_proof_file_ships_in_its_skill() {
    SKILLS.into_iter().map(|(id, _, _, _)| id).for_each(|skill| {
        Guide::find(skill).proofs.iter().for_each(|proofs| {
            let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.agents/skills").join(skill);
            assert!(folder.join(proofs.file).is_file(), "{skill}: {}", proofs.file);
            assert!(folder.join("lean/lean-toolchain").is_file(), "{skill}: lean/lean-toolchain");
        });
    });
}
#[test]
fn test_every_skill_has_a_guide() {
    SKILLS.into_iter().for_each(|(id, _, _, _)| {
        assert!(!Guide::find(id).workflows.is_empty(), "{id}");
    });
}
#[test]
fn test_every_workflow_starts_with_its_invocation() {
    SKILLS.into_iter().map(|(id, _, _, _)| id).for_each(|skill| {
        Guide::find(skill).workflows.iter().for_each(|workflow| {
            SKILL_AGENTS.iter().for_each(|agent| {
                let prompt = agent.prompt(workflow.prompt, skill);
                assert!(prompt.contains(&agent.invocation(skill)), "{} for {agent}: {prompt}", workflow.slug);
            });
            [Harness::ClaudeCode, Harness::Copilot].iter().for_each(|agent| {
                assert!(agent.prompt(workflow.prompt, skill).starts_with('/'), "{} for {agent}", workflow.slug);
            });
        });
    });
}
#[test]
fn test_every_praxis_topic_is_listed() {
    let declared = include_str!("../../../assets/generated/skills/praxis/SKILL.md")
        .lines()
        .find_map(|line| line.trim().strip_prefix("topics: "))
        .unwrap_or_default()
        .trim_matches('"')
        .split(", ")
        .map(|topic| if topic.starts_with("none") { "" } else { topic })
        .collect::<BTreeSet<_>>();
    let listed = Guide::find("praxis").topics.iter().map(|topic| topic.name).collect::<BTreeSet<_>>();
    assert!(!declared.is_empty());
    assert_eq!(listed, declared);
}
#[test]
fn test_every_rubric_has_a_command() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/generated/skills");
    SKILLS.iter().for_each(|(skill, _, _, _)| {
        let manifest = std::fs::read_to_string(folder.join(skill).join("manifest.json")).unwrap();
        let bundled = serde_json::from_str::<serde_json::Value>(&manifest).unwrap().get("rubric").is_some();
        assert_eq!(Guide::find(skill).rubric.is_some(), bundled, "{skill}");
    });
    let command = Guide::find("planning").rubric.as_ref().unwrap().command;
    assert!(command.contains("scripts/validate_wiki.py"));
}
#[test]
fn test_fragment_names_tab_or_section() {
    assert_eq!(Guide::fragment_skill("planning"), Some("planning"));
    assert_eq!(Guide::fragment_skill("diagrams-topics"), Some("diagrams"));
    assert_eq!(Guide::fragment_skill("praxis-rubric"), Some("praxis"));
    assert_eq!(Guide::fragment_skill("acorn-contract"), Some("acorn"));
    assert_eq!(Guide::fragment_skill("planningx"), None);
    assert_eq!(Guide::fragment_skill("downloaded-skills"), None);
    assert_eq!(Guide::fragment_skill(""), None);
}
#[test]
fn test_ids_are_stable_slugs_of_agent_names() {
    let ids = SKILL_AGENTS.iter().map(SkillAgent::id).collect::<Vec<_>>();
    assert_eq!(ids, ["codex", "claude-code", "github-copilot", "opencode"]);
}
#[test]
fn test_install_prompt_targets_agent_directory_and_digests() {
    let release = SkillRelease {
        archive: "aaa",
        definition: "ddd",
        revision: "rrr",
        skill: "planning",
        version: "1.2.3",
    };
    [
        (Harness::ClaudeCode, ".claude/skills/planning/SKILL.md", "/planning"),
        (Harness::Codex, ".agents/skills/planning/SKILL.md", "$planning"),
        (Harness::Copilot, ".github/skills/planning/SKILL.md", "/planning"),
        (Harness::OpenCode, ".opencode/skills/planning/SKILL.md", "@planning"),
    ]
    .into_iter()
    .for_each(|(agent, path, invocation)| {
        let prompt = release.install_prompt(&agent);
        ["planning-skill-1.2.3.zip", "aaa", "ddd", "rrr", path, invocation]
            .into_iter()
            .for_each(|expected| assert!(prompt.contains(expected), "{agent}: {expected}"));
    });
}
#[test]
fn test_marks_name_bundled_agent_artwork() {
    let marks = SKILL_AGENTS.iter().map(SkillAgent::mark).collect::<Vec<_>>();
    assert_eq!(marks, [Some("codex"), Some("claude"), Some("copilot"), None]);
}
#[test]
fn test_opencode_uses_at_mention() {
    assert_eq!(
        Harness::OpenCode.prompt("Use $acorn to inspect identifiers.", "acorn"),
        "Use @acorn to inspect identifiers."
    );
}
#[test]
fn test_parse_round_trips_and_defaults() {
    SKILL_AGENTS.iter().for_each(|agent| assert_eq!(&Harness::parse(&agent.id()), agent));
    assert_eq!(Harness::parse("unknown"), Harness::Codex);
}
