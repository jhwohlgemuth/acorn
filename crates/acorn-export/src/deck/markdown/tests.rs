#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;

fn blocks(markdown: &str) -> Vec<Block> {
    let parts = parse(markdown, &Sources::default()).parts;
    parts
        .into_iter()
        .map(|part| match part {
            | Part::Block(block) => block,
            | Part::Diagram(request) => panic!("unexpected diagram {}", request.target),
        })
        .collect()
}

#[test]
fn test_markdown_drops_and_counts_html_comments() {
    let markdown = "<!-- first\nsecond -->\n\nSeen <!-- inline --> text\n\n<div>\n<!-- in a block -->\n</div>\n\n`<!-- code -->`\n";
    let parsed = parse(markdown, &Sources::default());
    let text: String = blocks(markdown).iter().map(Block::text).collect::<Vec<_>>().join("|");
    assert_eq!(parsed.comments, 3);
    assert!(
        !text.contains("first") && !text.contains("inline") && !text.contains("in a block"),
        "{text}"
    );
    assert!(
        text.contains("Seen") && text.contains("<div>") && text.contains("<!-- code -->"),
        "{text}"
    );
    assert_eq!(runs("<!-- only -->"), []);
    assert_eq!(Run::text(&runs("one <!-- x -->two")), "one two");
}
#[test]
fn test_markdown_fences_without_a_known_language_stay_code() {
    assert_eq!(blocks("```rust\nfn main() {}\n```"), [Block::Code("fn main() {}".to_string())]);
}
#[test]
fn test_markdown_fields_join_continuation_lines() {
    let body = "- Status: ready\n- Outcome: One\n  two.\n- **Prerequisites:** none; `A-01`\n";
    let found = fields(body, &["outcome", "Prerequisites", "Missing"]);
    let text: Vec<String> = found.iter().map(|fact| format!("{}={}", fact.label, Run::text(&fact.value))).collect();
    assert_eq!(text, ["Outcome=One two.", "Prerequisites=none; A-01"]);
}
#[test]
fn test_markdown_keeps_html_as_text_and_drops_unsafe_links() {
    let parsed = parse(
        "<script>alert(1)</script>\n\nSee [bad](javascript:alert(1)) and [good](https://example.com) <b>x</b> ![pic](a.png)",
        &Sources::default(),
    );
    let Some(Part::Block(Block::Paragraph(html))) = parsed.parts.first() else {
        panic!("html is text")
    };
    assert_eq!(Run::text(html).trim(), "<script>alert(1)</script>");
    let Some(Part::Block(Block::Paragraph(runs))) = parsed.parts.get(1) else {
        panic!("a paragraph")
    };
    assert_eq!(Run::text(runs), "See bad and good <b>x</b> pic");
    let links: Vec<&str> = runs.iter().filter_map(|run| run.href.as_ref()).map(Href::as_str).collect();
    assert_eq!(links, ["https://example.com"]);
    assert_eq!(parsed.dropped, ["javascript:alert(1)", "a.png"]);
}
#[test]
fn test_markdown_lists_keep_depth_and_numbers() {
    let [Block::List(items)] = &blocks("3. three\n   - inner\n4. four **bold**\n")[..] else {
        panic!("one list")
    };
    let shape: Vec<(u8, Option<u64>, String)> = items.iter().map(|item| (item.depth, item.number, Run::text(&item.text))).collect();
    assert_eq!(
        shape,
        [
            (0, Some(3), "three".to_string()),
            (1, None, "inner".to_string()),
            (0, Some(4), "four bold".to_string())
        ]
    );
    assert_eq!(items[2].text[1].style, Style::Strong);
}
#[test]
fn test_markdown_tables_keep_every_cell() {
    let [Block::Table { header, rows }] = &blocks("| A | B |\n| --- | --- |\n| 1 | `2` |\n| 3 | |\n")[..] else {
        panic!("one table")
    };
    let text = |cells: &Vec<Vec<Run>>| cells.iter().map(|cell| Run::text(cell)).collect::<Vec<_>>();
    assert_eq!(text(header), ["A", "B"]);
    assert_eq!(rows.iter().map(text).collect::<Vec<_>>(), [["1", "2"], ["3", ""]]);
}
