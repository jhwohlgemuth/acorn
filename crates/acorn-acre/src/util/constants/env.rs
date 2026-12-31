//! Environment variable names used by programs that ACRE configures.

/// Variables that can hold or locate Claude Code's sign-in.
pub const CLAUDE_SIGN_IN: [&str; 3] = ["ANTHROPIC_API_KEY", "CLAUDE_CODE_OAUTH_TOKEN", "CLAUDE_CONFIG_DIR"];
/// Variables that can hold or locate Codex's sign-in.
pub const CODEX_SIGN_IN: [&str; 3] = ["CODEX_API_KEY", "CODEX_HOME", "OPENAI_API_KEY"];
/// Variables that can hold or locate GitHub Copilot's sign-in.
pub const COPILOT_SIGN_IN: [&str; 6] = [
    "COPILOT_GH_HOST",
    "COPILOT_GITHUB_TOKEN",
    "COPILOT_HOME",
    "GH_HOST",
    "GH_TOKEN",
    "GITHUB_TOKEN",
];
/// Variables that can hold the keys OpenCode signs in to model providers with.
pub const OPENCODE_SIGN_IN: [&str; 3] = ["ANTHROPIC_API_KEY", "GOOGLE_GENERATIVE_AI_API_KEY", "OPENAI_API_KEY"];
