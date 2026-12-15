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
}
