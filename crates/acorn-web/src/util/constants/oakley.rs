//! Oakley chat constants: connections, sample conversation and starter questions.

/// How Oakley can be connected, in the order shown: value, label, then title. A browser offers the first, and the rest name what Desktop adds.
pub const CONNECTIONS: [(&str, &str, &str); 5] = [
    ("browser", "Local", "Browser local tools"),
    ("acp", "Agent", "Installed ACP agent (Desktop)"),
    ("endpoint", "Endpoint", "OpenAI-compatible endpoint / Ollama (Desktop)"),
    ("needle", "Needle", "Offline one-shot route preview (Desktop)"),
    ("service", "Service", "ACORN assistant service with reviewed changes"),
];
/// Shown in place of a reply about a file that is no longer selected.
pub const LATE_REPLY: &str = "The selected file changed before Oakley answered, so the reply was discarded. Ask again.";
/// Where the ACORN assistant service listens by default.
pub const LOCAL_SERVICE: &str = "http://127.0.0.1:8787";
/// The example exchange an empty chat shows: speaker, then text.
pub const SAMPLE_CONVERSATION: [(&str, &str); 3] = [
    (
        "Oakley",
        "Hi, I'm Oakley. I explain research metadata and validation findings. My replies never change your files.",
    ),
    ("user", "Why is my selected file flagged?"),
    (
        "Oakley",
        "Share the file in Settings, then ask. I'll go through each finding and suggest fixes you can review before keeping any.",
    ),
];
/// Questions an empty chat offers to put in the message box.
pub const STARTER_QUESTIONS: [&str; 3] = ["Explain the selected file", "Why is this file flagged?", "What metadata is missing?"];
