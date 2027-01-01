//! Limits and texts of requests to Oakley, its actions and its replies.

/// Most actions in one reply.
pub const ACTION_LIMIT: usize = 8;
/// Said after a template, because models follow what they read last and a template can ask for bare JSON.
pub const ANSWER_RULES: &str = "# How to answer here
The template ends above. A person reads your answer in a chat, so its output format changes: write what it asks for as readable Markdown in the `text` of your own JSON object. Where it asks for JSON, give the same content in sentences or a list, and add the JSON in a fenced json block only if the person asked for JSON.";
/// Most places in a reply where a JSON answer is looked for.
pub const ANSWER_STARTS: usize = 32;
/// Largest input that a step keeps when it has to be shortened, in bytes.
pub const BRIEF_INPUT: usize = 512;
/// Largest value of such an input, in bytes.
pub const BRIEF_VALUE: usize = 280;
/// Most review cards in one reply.
pub const CARD_LIMIT: usize = 8;
/// Largest context that the assistant service accepts, in bytes.
pub const CONTEXT_LIMIT: usize = 256 * 1024;
/// Room for the line that says how much of a result was cut, in bytes.
pub const CUT_NOTE: usize = 80;
/// Most diagnostics one request may carry.
pub const DIAGNOSTIC_LIMIT: usize = 50;
/// Most edits in one review card.
pub const EDIT_LIMIT: usize = 8;
/// Longest text that an edit finds or writes, in characters.
pub const EDIT_TEXT: usize = 4096;
/// Most findings shared for one file.
pub const FINDING_LIMIT: usize = 50;
/// Characters of changed text that the description of a fix in an editor quotes.
pub const FIX_TEXT: usize = 120;
/// Longest file path sent as the label of a source, in characters.
pub const LABEL_LIMIT: usize = 256;
/// Most files that one list returns.
pub const LIST_LIMIT: usize = 400;
/// Hosts on this computer, which may be reached without HTTPS.
pub const LOOPBACK: [&str; 3] = ["127.0.0.1", "localhost", "[::1]"];
/// Most matches that one search returns.
pub const MATCH_LIMIT: usize = 100;
/// Longest line shown for a match, in characters.
pub const MATCH_WIDTH: usize = 240;
/// Largest message, in UTF-8 bytes.
pub const MESSAGE_LIMIT: usize = 8 * 1024;
/// Most connections listed for an entity.
pub const NEIGHBOR_LIMIT: usize = 120;
/// Part of the context that Oakley's notes may take, as a divisor.
pub const NOTES_SHARE: usize = 4;
/// Largest result of one action that the model gets back, in bytes.
pub const OUTPUT_LIMIT: usize = 48 * 1024;
/// Most text that one read returns, in bytes as part of a JSON string. A directly asked agent has room for at least one such read.
pub const READ_LIMIT: usize = 32 * 1024;
/// Most lines that one read returns.
pub const READ_LINES: usize = 1200;
/// Most references in one reply.
pub const REFERENCE_LIMIT: usize = 16;
/// Most entries that count as related to what is open.
pub const RELATED_LIMIT: usize = 40;
/// Keys that every reply has. It can also have `actions` and `refused`.
pub const REPLY_KEYS: [&str; 5] = ["cards", "grounding", "provenance", "references", "text"];
/// Longest text of a reply, in characters.
pub const REPLY_LIMIT: usize = 16_384;
/// File that every skill starts from.
pub const SKILL_DEFINITION: &str = "SKILL.md";
/// Largest serialized `source` object, in bytes.
pub const SOURCE_LIMIT: usize = 120 * 1024;
/// Longest name of a step, in characters.
pub const STEP_NAME_LIMIT: usize = 64;
/// Longest summary of a review card, in characters.
pub const SUMMARY_LIMIT: usize = 512;
/// What the name of every WebMCP tool starts with.
pub const TOOL_PREFIX: &str = "acorn_";
/// Most earlier turns sent with a message.
pub const TURN_COUNT: usize = 18;
/// Largest serialized earlier turns sent with a message, in bytes.
pub const TURNS_LIMIT: usize = 24 * 1024;
/// Most texts that Oakley wrote for one file that are remembered, so that undoing its changes leaves the earlier ones known.
pub const WRITTEN_LIMIT: usize = 16;
