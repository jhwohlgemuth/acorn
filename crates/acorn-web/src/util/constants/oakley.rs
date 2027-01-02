//! Oakley chat constants: connections and starter questions.

/// Largest context for an agent or endpoint that ACORN Desktop asks directly, with the actions and their results, in bytes.
pub const AGENT_LIMIT: usize = 126 * 1024;
/// Most that ACORN Desktop takes for one question to an agent or endpoint, in bytes.
pub const AGENT_REQUEST_LIMIT: usize = 256 * 1024;
/// Most results of actions that go to a directly asked agent, in bytes.
pub const AGENT_STEPS_LIMIT: usize = 64 * 1024;
/// How long Oakley stays awake after the last thing someone did with it, in milliseconds.
pub const AWAKE_MS: u32 = 45_000;
/// Shown after the person cancelled a message, which is not a failure.
pub const CANCELLED: &str = "Cancelled";
/// What Oakley is asked when the person has it check its last answer. It ends with [`NO_MISTAKES`], by which a reply is recognized.
pub const CHECK_QUESTION: &str = "Check your last answer. Compare each statement in it with what you read for it, in the steps and the context. \
List every statement that they contradict or do not support: quote its exact words, then the passage that shows it. \
Leave out what is right, and change nothing. If there is nothing to list, reply only with: I found no mistakes.";
/// How Oakley can be connected, in the order shown: value, label, then title. A browser offers the first, and the rest name what Desktop adds.
pub const CONNECTIONS: [(&str, &str, &str); 5] = [
    ("browser", "Local", "Browser local tools"),
    ("acp", "Agent", "Installed ACP agent (Desktop)"),
    ("endpoint", "Endpoint", "OpenAI-compatible endpoint / Ollama (Desktop)"),
    ("needle", "Needle", "Offline one-shot route preview (Desktop)"),
    ("service", "Service", "ACORN assistant service with reviewed changes"),
];
/// Why a review draft could not be kept.
pub const DRAFT_NOT_KEPT: &str = "The file changed after the draft was made, so the draft was not kept.";
/// Why a review draft waits while its file has other unsaved changes.
pub const DRAFT_WAITS: &str = "The Review editor has unsaved changes to this file. Save or discard them there first, then save this draft.";
/// Where the ACORN assistant service listens by default.
pub const LOCAL_SERVICE: &str = "http://127.0.0.1:8787";
/// What Oakley replies to [`CHECK_QUESTION`] when it finds nothing wrong.
pub const NO_MISTAKES: &str = "I found no mistakes.";
/// Shown when the reply to [`CHECK_QUESTION`] checked nothing.
pub const NOT_CHECKED: &str = "Oakley did not check its answer. Try again, or use a larger model.";
/// Most of the reason why an action failed that a later question carries, in bytes.
pub const REASON_LIMIT: usize = 200;
/// How often Oakley can ask for actions before it has to answer.
pub const ROUND_LIMIT: usize = 8;
/// How often to look whether an earlier request has ended, in milliseconds.
pub const SLOT_MS: u32 = 50;
/// How many words in a row a check has to share with the answer, so that it is about a statement in it.
pub const SHARED_WORDS: usize = 3;
/// How long the avatar shows that Oakley answered, in milliseconds.
pub const SPEAKING_MS: u32 = 3_000;
/// Questions an empty chat offers to put in the message box.
pub const STARTER_QUESTIONS: [&str; 4] = ["Explain this", "Find connections", "Assess with ASPECT", "Draw a diagram"];
/// Most actions for one question.
pub const STEP_LIMIT: usize = 40;
/// Most results of actions that go to the assistant service, in bytes.
pub const STEPS_LIMIT: usize = 240 * 1024;
/// Shown in the chat's own window when it no longer has the chat.
pub const WINDOW_LEFT: &str = "Use the chat beside the ACORN workspace, or open it in its own place from there.";
/// Why the chat did not open in its own window.
pub const WINDOW_REFUSED: &str = "Your browser did not open the chat. Allow pop-ups for this site, then try again.";
