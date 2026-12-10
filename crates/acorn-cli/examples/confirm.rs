//! Try the CLI's interactive multi-select and Yes and No buttons in a terminal.
#[cfg(not(test))]
use color_eyre::eyre::Result;
#[cfg(not(test))]
use interactive::{PromptOutcome, Viewport};

// Share the command renderer; its own PTY tests belong to the CLI test binary.
#[cfg(not(test))]
#[allow(dead_code)]
#[path = "../src/io/interactive/mod.rs"]
mod interactive;
#[cfg(not(test))]
fn main() -> Result<()> {
    let fields = ["title", "creators", "keywords", "funding"].map(String::from);
    Viewport::open()
        .and_then(|mut viewport| {
            viewport
                .choose_many("Choose up to two fields to update", &fields, 2, false)
                .and_then(|chosen| match chosen {
                    | PromptOutcome::Cancelled => Ok((PromptOutcome::Cancelled, None)),
                    | PromptOutcome::Selected(indices) => viewport
                        .confirm("Apply the sample change?", false)
                        .map(|confirmed| (PromptOutcome::Selected(indices), Some(confirmed))),
                })
        })
        .map(|(chosen, confirmed)| {
            match chosen {
                | PromptOutcome::Cancelled => println!("Field selection cancelled"),
                | PromptOutcome::Selected(indices) => {
                    let names = indices
                        .iter()
                        .filter_map(|index| fields.get(*index).map(String::as_str))
                        .collect::<Vec<_>>();
                    println!(
                        "Fields selected: {}",
                        if names.is_empty() { "none".to_string() } else { names.join(", ") }
                    );
                }
            }
            match confirmed {
                | None => {}
                | Some(PromptOutcome::Cancelled) => println!("Cancelled"),
                | Some(PromptOutcome::Selected(true)) => println!("Yes selected"),
                | Some(PromptOutcome::Selected(false)) => println!("No selected"),
            }
        })
}
