//! Agent-specific workflow prompts for each bundled skill's tab.
use acorn_schema::agent::Harness;
use acorn_web::util::constants::skills::SKILL_AGENTS;

/// Skill invocation syntax of a coding agent; workflow prompts support the agents in [`SKILL_AGENTS`].
pub(crate) trait SkillAgent: Sized {
    /// Agent selected when none is chosen or a choice value is unknown.
    fn fallback() -> Self;
    /// Stable identifier used as the choice value, such as `claude-code`.
    fn id(&self) -> String;
    /// Invocation token for a skill, such as `$acorn` or `/acorn`.
    fn invocation(&self, skill: &str) -> String;
    /// Fragment ID of the agent's mark in `agent-marks.svg`, when the app ships one.
    fn mark(&self) -> Option<&'static str>;
    /// Parses a choice value; unknown values select [`SkillAgent::fallback`].
    fn parse(value: &str) -> Self;
    /// Rewrites a Codex-style prompt (`Use $skill [topic] to …`) in this agent's syntax.
    ///
    /// Claude Code and GitHub Copilot run a skill only when its slash command starts the message, so
    /// `Use $praxis sort to order …` becomes `/praxis sort order …`.
    fn prompt(&self, prompt: &str, skill: &str) -> String;
    /// Project skill directory the agent discovers skills in, such as `.claude/skills`.
    fn skills_directory(&self) -> &'static str;
}
/// One bundled skill release, identified by the digests an agent verifies while installing it.
pub(crate) struct SkillRelease<'a> {
    /// SHA-256 of the downloaded skill archive.
    pub archive: &'a str,
    /// SHA-256 of the release's `SKILL.md`.
    pub definition: &'a str,
    /// Digest of every file in the release.
    pub revision: &'a str,
    /// Skill ID, such as `planning`.
    pub skill: &'a str,
    /// App version the archive file name carries.
    pub version: &'a str,
}
/// Harnesses outside [`SKILL_AGENTS`] use the Codex syntax.
impl SkillAgent for Harness {
    fn fallback() -> Self {
        Self::Codex
    }
    fn id(&self) -> String {
        self.to_string().to_lowercase().replace(' ', "-")
    }
    fn invocation(&self, skill: &str) -> String {
        match self {
            | Self::ClaudeCode | Self::Copilot => format!("/{skill}"),
            | Self::OpenCode => format!("@{skill}"),
            | Self::Codex | Self::CodexCli | Self::CursorCli | Self::GeminiCli | Self::MiniSweAgent | Self::Terminus2 | Self::Other(_) => {
                format!("${skill}")
            }
        }
    }
    fn mark(&self) -> Option<&'static str> {
        match self {
            | Self::ClaudeCode => Some("claude"),
            | Self::Codex | Self::CodexCli => Some("codex"),
            | Self::Copilot => Some("copilot"),
            | Self::CursorCli | Self::GeminiCli | Self::MiniSweAgent | Self::OpenCode | Self::Terminus2 | Self::Other(_) => None,
        }
    }
    fn parse(value: &str) -> Self {
        SKILL_AGENTS.into_iter().find(|agent| agent.id() == value).unwrap_or_else(Self::fallback)
    }
    fn prompt(&self, prompt: &str, skill: &str) -> String {
        let codex = Self::Codex.invocation(skill);
        let lead = format!("Use {codex}");
        let replaced = prompt.replace(&codex, &self.invocation(skill));
        let leading = prompt
            .strip_prefix(lead.as_str())
            .and_then(|rest| rest.split_once(" to "))
            .map(|(topic, task)| format!("/{skill}{topic} {task}"));
        match self {
            | Self::ClaudeCode | Self::Copilot => leading.unwrap_or(replaced),
            | Self::OpenCode => replaced,
            | Self::Codex | Self::CodexCli | Self::CursorCli | Self::GeminiCli | Self::MiniSweAgent | Self::Terminus2 | Self::Other(_) => {
                prompt.to_owned()
            }
        }
    }
    fn skills_directory(&self) -> &'static str {
        match self {
            | Self::ClaudeCode => ".claude/skills",
            | Self::Copilot => ".github/skills",
            | Self::OpenCode => ".opencode/skills",
            | Self::Codex | Self::CodexCli | Self::CursorCli | Self::GeminiCli | Self::MiniSweAgent | Self::Terminus2 | Self::Other(_) => {
                ".agents/skills"
            }
        }
    }
}
impl SkillRelease<'_> {
    /// Copyable instructions that have `agent` install this release, or update an older copy in place.
    pub(crate) fn install_prompt(&self, agent: &Harness) -> String {
        let Self {
            archive,
            definition,
            revision,
            skill,
            version,
        } = self;
        let directory = agent.skills_directory();
        let invocation = agent.invocation(skill);
        format!(
            "Install or update the {skill} agent skill in this repository from the archive I downloaded from ACORN v{version}, {skill}-skill-{version}.zip; ask me for its path if you cannot find it.\n\
             1. Verify the archive's SHA-256 is {archive}. Stop and tell me if it differs.\n\
             2. If {directory}/{skill}/SKILL.md exists and its SHA-256 is {definition}, report that the skill is current and change nothing.\n\
             3. Otherwise list any local edits in {directory}/{skill}/ and ask me before discarding them. Then replace that folder with the archive's {skill}/ folder, removing files the archive no longer contains.\n\
             4. Do not run any script from the skill. Report the installed revision {revision} and tell me to start a new session and invoke the skill with {invocation}."
        )
    }
}
