//! Bundled agent skill constants: the declared skills and their canonical source.

/// One bundled skill's catalog ID, tab label, purpose and repository source path.
pub const SKILLS: [(&str, &str, &str, &str); 3] = [
    (
        "acorn",
        "ACORN",
        "Research metadata workflows for your agent.",
        "crates/acorn-cli/assets/skills/acorn",
    ),
    (
        "planning",
        "Planning",
        "Phased .wiki plans, source-backed drafts and claim review for your agent.",
        ".agents/skills/planning",
    ),
    (
        "praxis",
        "Praxis",
        "ACORN Rust rules, code review, declaration order, rubric checks and commit messages for your agent.",
        ".agents/skills/praxis",
    ),
];
/// Repository tree URL that each skill's source path is appended to.
pub const SOURCE_TREE_URL: &str = "https://code.ornl.gov/metascience/acorn/-/tree/main/";
