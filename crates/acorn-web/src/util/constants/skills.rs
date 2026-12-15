//! Bundled agent skill constants: the declared skills, their canonical source, supported agents and each skill's workflow guide.
use acorn_schema::agent::Harness;

/// Workflows and operating contract of the ACORN research metadata skill.
pub const ACORN_GUIDE: Guide = Guide {
    categories: &["Validate", "Convert", "Inspect", "Review"],
    contract: &[
        Commitment {
            detail: "Generate the schema and read current --help before relying on fields, standards, flags or output paths. Never work from a remembered sample.",
            title: "Schema and help are authoritative",
        },
        Commitment {
            detail: "Choose one input selection mode and run the narrowest command that proves the requested outcome.",
            title: "Narrowest scope",
        },
        Commitment {
            detail: "Run format, link and export with --dry-run first, then inspect the diff and re-run acorn check on the affected scope.",
            title: "Preview before mutating",
        },
        Commitment {
            detail: "Do not normalize or rewrite adjacent metadata without authorization. Keep command syntax separate from schema advice.",
            title: "Preserve authored metadata",
        },
        Commitment {
            detail: "Confirm exported PDF, PowerPoint, BagIt, JSON and YAML files exist and parse. A success banner is not completion.",
            title: "Verify artifacts",
        },
        Commitment {
            detail: "Separate validation failures from tool or runtime failures. --no-fail is never proof that validation succeeded.",
            title: "Honest failures",
        },
        Commitment {
            detail: "Respect --offline and report which network-backed checks or downloads were unavailable instead of presenting reduced coverage as success.",
            title: "Offline coverage",
        },
        Commitment {
            detail: "Report the exact command, affected paths, verification result, skipped checks and unverified assumptions.",
            title: "Report what ran",
        },
    ],
    icon: "filecheck",
    workflows: &[
        Workflow {
            category: "Validate",
            description: "Check a research activity and understand what needs attention.",
            icon: "filecheck",
            prompt: "Use $acorn to validate this research activity and explain each diagnostic before suggesting changes.",
            slug: "research-activity",
            title: "Validate metadata",
            tool: Some("research-activity"),
        },
        Workflow {
            category: "Validate",
            description: "Check a CITATION.cff, DataCite, or other standard file against its own rules.",
            icon: "filecheck",
            prompt: "Use $acorn to validate this CITATION.cff against its metadata standard and explain each finding before suggesting changes.",
            slug: "metadata-standard",
            title: "Validate a metadata standard",
            tool: Some("metadata-standard"),
        },
        Workflow {
            category: "Convert",
            description: "Map metadata to DataCite and review any information lost in conversion.",
            icon: "shuffle",
            prompt: "Use $acorn to convert this metadata to DataCite and explain any conversion losses.",
            slug: "crosswalk",
            title: "Convert metadata",
            tool: Some("crosswalk"),
        },
        Workflow {
            category: "Convert",
            description: "Normalize metadata syntax and vocabulary, then review what changed.",
            icon: "code",
            prompt: "Use $acorn to format this metadata with strict RAD vocabulary matching and summarize every change it makes.",
            slug: "format",
            title: "Format metadata",
            tool: Some("format"),
        },
        Workflow {
            category: "Inspect",
            description: "Check identifier syntax locally, without resolving identifiers online.",
            icon: "eye",
            prompt: "Use $acorn to inspect the identifiers in this document without resolving them on the network.",
            slug: "inspect",
            title: "Inspect identifiers",
            tool: Some("inspect"),
        },
        Workflow {
            category: "Inspect",
            description: "Find and normalize DOIs, ORCID iDs, and other identifiers in text.",
            icon: "search",
            prompt: "Use $acorn to find and normalize the persistent identifiers in this text without resolving them on the network.",
            slug: "discover",
            title: "Discover identifiers",
            tool: Some("discover"),
        },
        Workflow {
            category: "Review",
            description: "Assess readability and find ways to make research text clearer.",
            icon: "book",
            prompt: "Use $acorn to assess this research summary’s readability and suggest clearer wording.",
            slug: "readability",
            title: "Review research text",
            tool: Some("readability"),
        },
        Workflow {
            category: "Review",
            description: "Check how findable, accessible, interoperable, and reusable metadata is.",
            icon: "shield",
            prompt: "Use $acorn to assess how well this research activity follows the FAIR principles and suggest the improvements with the most impact.",
            slug: "fair",
            title: "Assess FAIR alignment",
            tool: Some("fair"),
        },
        Workflow {
            category: "Review",
            description: "Compare two versions of a document and summarize what meaningfully changed.",
            icon: "diff",
            prompt: "Use $acorn to compare these two versions of this research activity and summarize the meaningful content changes.",
            slug: "diff",
            title: "Review changes",
            tool: Some("diff"),
        },
    ],
};
/// Guide shown for a skill ID without bundled content.
pub const EMPTY_GUIDE: Guide = Guide {
    categories: &[],
    contract: &[],
    icon: "book",
    workflows: &[],
};
/// Workflows and operating contract of the Planning skill.
pub const PLANNING_GUIDE: Guide = Guide {
    categories: &["Plan", "Implement", "Write", "Review"],
    contract: &[
        Commitment {
            detail: "Epics use execution: coordination and link executable child plans. They have no phases or independent effort estimate.",
            title: "Epics coordinate plans",
        },
        Commitment {
            detail: "Set created and updated together on creation; keep created and refresh updated after every change to a plan or its supporting files.",
            title: "Plan and Epic dates",
        },
        Commitment {
            detail: "A phased plan is in progress only while a remaining phase is in progress. Reconcile plan status when that phase ends.",
            title: "Status follows active phases",
        },
        Commitment {
            detail: "Every executable phase fits at most five active agent hours. External waiting is a prerequisite, not phase time.",
            title: "Five-hour slices",
        },
        Commitment {
            detail: "Each phase names one write set, one primary lock, focused validation and a clean handoff.",
            title: "Mergeable handoffs",
        },
        Commitment {
            detail: "Inspect code and test results for repository claims; open primary sources for article claims. Record verified, incorrect or unresolved verdicts.",
            title: "Traceable evidence",
        },
        Commitment {
            detail: "Completed phases and plans are removed after durable evidence is preserved. Unfinished phases keep their stable IDs.",
            title: "Remaining work only",
        },
        Commitment {
            detail: "Check affected plans every planning session. Review the whole active portfolio at least monthly and record the evidence in its root index.",
            title: "Regular currency checks",
        },
        Commitment {
            detail: "Compact progress notes preserve decisions, validation, blockers and the next action. Recheck affected evidence and stop unproductive retries.",
            title: "Resume with context",
        },
        Commitment {
            detail: "Validate each outcome before advancing. A validation defect becomes a new bounded repair phase instead of silently expanding the active one.",
            title: "Review before completion",
        },
    ],
    icon: "planning",
    workflows: &[
        Workflow {
            category: "Plan",
            description: "Ground a plan in the current repository and divide the remaining work into mergeable phases.",
            icon: "planning",
            prompt: "Use $planning to create or update a .wiki plan for: <describe the goal>.",
            slug: "create-plan",
            title: "Create or update a plan",
            tool: Some("planning"),
        },
        Workflow {
            category: "Plan",
            description: "Turn the portfolio into a read-only, ordered briefing with clear next actions and parallel work.",
            icon: "list",
            prompt: "Use $planning to inspect the .wiki portfolio without changing files. Present it as a concise briefing in recommended execution order. For each active plan, show its outcome, current status, dependencies or blockers, and the next concrete phase. Separate coordination-only Epics from executable plans, call out work that can proceed in parallel, and end with a numbered \"What to do next\" list.",
            slug: "briefing",
            title: "Understand plans and next steps",
            tool: Some("planning"),
        },
        Workflow {
            category: "Implement",
            description: "Continue through ready phases, validate each outcome, and save checkpoints across sessions.",
            icon: "play",
            prompt: "Use $planning to implement .wiki/<plan>.md or .wiki/<plan>/index.md through eligible phases within its scope. Validate each outcome and save a compact handoff in .wiki/progress.md.",
            slug: "implement-plan",
            title: "Implement a long plan",
            tool: Some("planning"),
        },
        Workflow {
            category: "Implement",
            description: "Implement one bounded phase, validate it, and reconcile the plan with the resulting evidence.",
            icon: "check",
            prompt: "Use $planning to execute phase <PHASE-ID> in .wiki/<plan>.md or .wiki/<plan>/index.md.",
            slug: "execute-phase",
            title: "Execute one phase",
            tool: Some("planning"),
        },
        Workflow {
            category: "Implement",
            description: "Reconcile the saved handoff with the current tree and continue the first unfinished action.",
            icon: "reset",
            prompt: "Use $planning to read the implementation section of .wiki/progress.md, inspect its referenced plan and validation evidence, and continue from the next unfinished action. Update .wiki/progress.md.",
            slug: "resume-implementation",
            title: "Resume implementation",
            tool: None,
        },
        Workflow {
            category: "Write",
            description: "Outline an article from sources, review factual claims, and save the draft and checks.",
            icon: "file",
            prompt: "Use $planning to draft an article about <topic> from sources/. Open primary sources, ask evidence-reviewer to check claims, correct errors, and save drafts/article.md, drafts/checks.md, and .wiki/progress.md.",
            slug: "write-draft",
            title: "Write a draft",
            tool: None,
        },
        Workflow {
            category: "Write",
            description: "Inspect the recorded draft and checks, then continue without repeating unaffected review work.",
            icon: "reset",
            prompt: "Use $planning to read .wiki/progress.md and inspect the referenced draft and checks. Continue from the recorded next action and update the progress note.",
            slug: "resume-draft",
            title: "Resume a draft",
            tool: None,
        },
        Workflow {
            category: "Review",
            description: "Check opened primary sources and identify the evidence missing from unresolved claims.",
            icon: "search",
            prompt: "Use $planning to review <draft-path> against its source material and opened primary sources. Return a table of claim, verdict, source URL, and required correction using verified, incorrect, or unresolved.",
            slug: "review-claims",
            title: "Review factual claims",
            tool: None,
        },
        Workflow {
            category: "Review",
            description: "Check every plan against current evidence while planning work is active, then prune finished work.",
            icon: "eye",
            prompt: "Use $planning to review the currency of every .wiki plan against current code, tests, documentation, and history. Prune completed or obsolete work, retire finished plans, and record the review date, evidence scope, and blockers in the root index.",
            slug: "plan-currency",
            title: "Review plan currency",
            tool: Some("planning"),
        },
        Workflow {
            category: "Review",
            description: "Rank remaining work and reconcile dependencies, indexes, and parallel execution lanes.",
            icon: "graph",
            prompt: "Use $planning to review the .wiki portfolio and recommend the next independently mergeable phases.",
            slug: "review-portfolio",
            title: "Review the portfolio",
            tool: Some("planning"),
        },
    ],
};
/// Workflows and operating contract of the Praxis Rust skill.
pub const PRAXIS_GUIDE: Guide = Guide {
    categories: &["Check", "Write", "Review", "Commit"],
    contract: &[
        Commitment {
            detail: "Load only the reference the topic routes to. The repository's root AGENTS.md holds the always-on rules these references explain.",
            title: "One reference at a time",
        },
        Commitment {
            detail: "Topics work on Rust lines that differ from the merge base with main. Sorting and edits stay within that changed scope.",
            title: "Changed scope only",
        },
        Commitment {
            detail: "The pre-commit check reports findings and changes code only when you ask it to.",
            title: "Report before editing",
        },
        Commitment {
            detail: "Every error-severity make rubric-check finding on a changed line is fixed before committing; warnings and hints are listed.",
            title: "Rubric errors block commits",
        },
        Commitment {
            detail: "Run cargo fmt --check and cargo clippy for each affected crate. Never run workspace-wide formatting.",
            title: "Crate-scoped lint",
        },
        Commitment {
            detail: "Each finding gives file:line, its PRX-* ID or lint, and the smallest fix as code, grouped as Must fix, Should fix and Consider.",
            title: "Cited findings",
        },
        Commitment {
            detail: "No ? operators, no early returns, one-line conditions and no bare unwrap in production code.",
            title: "ACORN control flow",
        },
        Commitment {
            detail: "Suppress a rule only with // ast-grep-ignore: <rule-id> on the line above and the reason in the same comment.",
            title: "Deliberate exceptions",
        },
        Commitment {
            detail: "Rubric rules ship as data. Installing the skill never installs or runs ast-grep; nothing runs until you run make rubric-check.",
            title: "Nothing runs on install",
        },
    ],
    icon: "code",
    workflows: &[
        Workflow {
            category: "Check",
            description: "Run the rubric, format and lint checks on your changes and get a ready-to-commit verdict.",
            icon: "shield",
            prompt: "Use $praxis to run the pre-commit check on my current changes. Report whether they are ready to commit, then group findings as Must fix, Should fix and Consider.",
            slug: "pre-commit",
            title: "Pre-commit check",
            tool: None,
        },
        Workflow {
            category: "Check",
            description: "Run the ast-grep rubric on changed lines and explain each finding with its rule.",
            icon: "filecheck",
            prompt: "Use $praxis rubric to run make rubric-check and explain each finding on my changed lines with its PRX rule ID and the smallest fix.",
            slug: "rubric-check",
            title: "Run rubric checks",
            tool: None,
        },
        Workflow {
            category: "Write",
            description: "Refactor changed Rust to ACORN's control-flow and shape rules without changing behavior.",
            icon: "code",
            prompt: "Use $praxis rust to refactor the Rust changed on this branch so it follows ACORN's control-flow and shape rules without changing behavior.",
            slug: "rust",
            title: "Write Rust to ACORN rules",
            tool: None,
        },
        Workflow {
            category: "Write",
            description: "Order declarations, impl blocks and tests in the changed scope.",
            icon: "sort-asc",
            prompt: "Use $praxis sort to order declarations, impl blocks and tests in the changed scope.",
            slug: "sort",
            title: "Order declarations",
            tool: None,
        },
        Workflow {
            category: "Write",
            description: "Add a schema field, CLI command, analyzer or export change by following its ACORN recipe.",
            icon: "list",
            prompt: "Use $praxis tasks to add <a schema field, CLI command, analyzer or export change> by following its ACORN recipe, including tests and documentation.",
            slug: "tasks",
            title: "Follow a recipe",
            tool: None,
        },
        Workflow {
            category: "Write",
            description: "Replace bare unwraps with color-eyre errors and eserde entry points.",
            icon: "alert",
            prompt: "Use $praxis errors to replace bare unwraps in the changed production code with color-eyre errors, using eserde for user-facing JSON entry points.",
            slug: "errors",
            title: "Fix unwraps and errors",
            tool: None,
        },
        Workflow {
            category: "Review",
            description: "Review changed Rust in priority order, citing rule IDs and the smallest fix for each finding.",
            icon: "eye",
            prompt: "Use $praxis review to review the Rust changed on this branch in priority order, citing PRX rule IDs and the smallest fix for each finding.",
            slug: "review",
            title: "Review Rust changes",
            tool: None,
        },
        Workflow {
            category: "Review",
            description: "Explain what a rule requires, its severity and which tool enforces it.",
            icon: "search",
            prompt: "Use $praxis rubric to explain rule <PRX-ID>: what it requires, its severity, which tool enforces it and how to fix a violation.",
            slug: "rule",
            title: "Look up a rule",
            tool: None,
        },
        Workflow {
            category: "Commit",
            description: "Draft a Conventional Commits-style message for every uncommitted change.",
            icon: "file",
            prompt: "Use $praxis git to draft a Conventional Commits-style message for all uncommitted changes.",
            slug: "git",
            title: "Draft a commit message",
            tool: None,
        },
        Workflow {
            category: "Commit",
            description: "Write only the commit subject line for every uncommitted change.",
            icon: "diff",
            prompt: "Use $praxis oneline to write a one-line commit message for all uncommitted changes.",
            slug: "oneline",
            title: "One-line commit message",
            tool: None,
        },
    ],
};
/// Coding agents whose skill invocation syntax the workflow prompts support, in display order; the first is the default.
pub const SKILL_AGENTS: [Harness; 4] = [Harness::Codex, Harness::ClaudeCode, Harness::Copilot, Harness::OpenCode];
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
/// One commitment the skill makes about how an agent works.
pub struct Commitment {
    /// What the commitment requires.
    pub detail: &'static str,
    /// Short heading.
    pub title: &'static str,
}
/// Content specific to one bundled skill.
pub struct Guide {
    /// Workflow filter categories, in display order; position selects the accent tone.
    pub categories: &'static [&'static str],
    /// Rules the skill follows whenever it runs.
    pub contract: &'static [Commitment],
    /// Tab icon.
    pub icon: &'static str,
    /// Copyable prompts that invoke the skill.
    pub workflows: &'static [Workflow],
}
/// A copyable prompt that invokes the skill for one task.
pub struct Workflow {
    /// Filter category; one of the guide's categories.
    pub category: &'static str,
    /// One-sentence summary.
    pub description: &'static str,
    /// Card icon.
    pub icon: &'static str,
    /// Prompt text copied into an agent session.
    pub prompt: &'static str,
    /// Stable slug used for the downloaded prompt's file name.
    pub slug: &'static str,
    /// Card heading.
    pub title: &'static str,
    /// Related app page, when one exists.
    pub tool: Option<&'static str>,
}
impl Guide {
    /// Returns the guide for a bundled skill ID; unknown IDs get an empty guide.
    pub fn find(id: &str) -> &'static Self {
        match id {
            | "acorn" => &ACORN_GUIDE,
            | "planning" => &PLANNING_GUIDE,
            | "praxis" => &PRAXIS_GUIDE,
            | _ => &EMPTY_GUIDE,
        }
    }
    /// Returns the skill whose tab a URL fragment names: the skill ID itself, or a `{id}-{section}` anchor.
    pub fn fragment_skill(fragment: &str) -> Option<&'static str> {
        ["acorn", "planning", "praxis"]
            .into_iter()
            .find(|id| fragment.strip_prefix(id).is_some_and(|rest| rest.is_empty() || rest.starts_with('-')))
    }
    /// Returns the accent tone index for a category.
    pub fn tone(&self, category: &str) -> usize {
        self.categories.iter().position(|name| *name == category).unwrap_or_default()
    }
}
