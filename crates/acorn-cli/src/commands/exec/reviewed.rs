//! Fixed JSON effect review and explicit retained-proposal apply.
use crate::cli::arguments::ExecHookReview;
#[cfg(feature = "exec")]
use crate::io::write_stdout;
#[cfg(feature = "exec")]
use acorn::exec::reviewed;
#[cfg(feature = "exec")]
use acorn_host::fs::read_text_bounded;
use color_eyre::eyre::{eyre, Result};
#[cfg(feature = "exec")]
use serde_json::Value;
use std::path::Path;

pub(crate) fn apply(path: &Path, yes: bool) -> Result<()> {
    #[cfg(feature = "exec")]
    {
        if !yes {
            Err(eyre!("Review exact hook writes and supply --yes before applying"))
        } else {
            read_text_bounded(path, 16 * 1024 * 1024)
                .map_err(Into::into)
                .and_then(|text| eserde::json::from_str::<Value>(&text).map_err(Into::into))
                .and_then(|review| reviewed::apply(&review))
                .and_then(|value| serde_json::to_string_pretty(&value).map_err(Into::into))
                .map(write_stdout)
        }
    }
    #[cfg(not(feature = "exec"))]
    {
        let _ = (path, yes);
        Err(eyre!("Rebuild with the exec feature to apply hooks"))
    }
}
pub(crate) fn review(arguments: &ExecHookReview, offline: bool) -> Result<()> {
    #[cfg(feature = "exec")]
    {
        let ExecHookReview {
            script,
            manifest,
            input,
            root,
            hook,
            expected,
            network,
        } = arguments;
        let result = match expected {
            | None => reviewed::inspect(script, manifest, input, root, *hook),
            | Some(path) => read_text_bounded(path, 16 * 1024 * 1024)
                .map_err(Into::into)
                .and_then(|text| eserde::json::from_str::<Value>(&text).map_err(Into::into))
                .and_then(|expected| reviewed::evaluate(script, manifest, input, root, *hook, &expected, *network && !offline)),
        };
        result
            .and_then(|value| serde_json::to_string_pretty(&value).map_err(Into::into))
            .map(write_stdout)
    }
    #[cfg(not(feature = "exec"))]
    {
        let _ = (arguments, offline);
        Err(eyre!("Rebuild with the exec feature to review hooks"))
    }
}
