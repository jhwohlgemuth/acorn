//! Texts and limits of the fixture provider.
use core::time::Duration;

/// Most of the context that `fixture:context` repeats, in characters.
pub(crate) const ECHO: usize = 400;
/// Exact text the contract's proposal example replaces.
pub(crate) const EXAMPLE: &str = "\"title\": 1";
/// Start of an identifier that the fixture suggests as metadata.
pub(crate) const IDENTIFIER: &str = "10.";
/// Quote that stands in no document, which the service must drop.
pub(crate) const INVENTED: &str = "The fixture invented this quote.";
/// Reply to `fixture:markdown`: a heading, a list, a code block and one diagram of each kind.
pub(crate) const MARKDOWN: &str = "## Fixture heading\n\n- First item\n- **Second** item\n\n```json\n{\"title\": \"Fixture\", \"count\": 2}\n```\n\n\
```mermaid\nflowchart LR\n  A[Start] --> B[End]\n```\n\n```pikchr\nbox \"Start\"; arrow; box \"End\"\n```\n";
/// Reply to `fixture:markup` on a profile: text that would act if a page showed it as HTML.
pub(crate) const MARKUP: &str = "<img src=\"x\" onerror=\"document.title = 'fixture markup ran'\"><b>Bold</b>";
/// Longest quote the fixture copies, in characters.
pub(crate) const MAX_LINE: usize = 200;
/// Longest title the fixture revises, in characters.
pub(crate) const MAX_TITLE: usize = 200;
/// Wait before the `fixture:slow` reply, so a test can cancel it.
pub(crate) const SLOW: Duration = Duration::from_secs(5);
/// Key of a title the fixture can revise.
pub(crate) const TITLE_KEY: &str = "\"title\":";
/// What `fixture:tools` asks for before it replies.
pub(crate) const TOOL_REQUEST: &str = r#"{"tools": [{"name": "compare_big_o", "input": {"left": "O(n)", "right": "O(n^2)"}}]}"#;
