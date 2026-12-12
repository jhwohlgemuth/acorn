//! Markdown link extraction and bounded target resolution.
use super::document::{Line, Origin};
use super::path::{bucket_parent, join};
use super::portfolio::RootIndex;
use super::{DiagnosticCode, Id, Link, LinkKind, LinkTarget};
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::util::MimeType;
use acorn_core::{Diagnostic, Severity};

fn destination(href: &str) -> String {
    let trimmed = href.trim();
    let unwrapped = trimmed.strip_prefix('<').and_then(|inner| inner.strip_suffix('>'));
    unwrapped
        .unwrap_or_else(|| trimmed.split_whitespace().next().unwrap_or_default())
        .to_string()
}
/// Links outside fenced code, classified by their nearest heading and resolved within the bucket.
pub(super) fn links(lines: &[Line<'_>], document_path: &str, index: &RootIndex<'_>, origin: Origin<'_>) -> (Vec<Link>, Vec<Diagnostic>) {
    let headed: Vec<(LinkKind, &Line<'_>)> = lines
        .iter()
        .filter(|line| !line.fenced)
        .scan(LinkKind::Reference, |kind, line| {
            let heading = line.text.trim_start_matches('#');
            let is_heading = line.text.starts_with('#') && heading.starts_with(' ') && line.text.len().saturating_sub(heading.len()) <= 6;
            *kind = match is_heading {
                | true => LinkKind::new(heading),
                | false => *kind,
            };
            Some((*kind, line))
        })
        .collect();
    let found: Vec<(Link, Option<Diagnostic>)> = headed
        .iter()
        .flat_map(|(kind, line)| {
            markdown_links(line.text).into_iter().map(|(text, href)| {
                let (target, diagnostic) = resolve(&href, document_path, index, origin, line.number);
                let link = Link {
                    href,
                    kind: *kind,
                    line: line.number,
                    target,
                    text,
                };
                (link, diagnostic)
            })
        })
        .collect();
    let diagnostics = found.iter().filter_map(|(_, diagnostic)| diagnostic.clone()).collect();
    (found.into_iter().map(|(link, _)| link).collect(), diagnostics)
}
fn markdown_links(line: &str) -> Vec<(String, String)> {
    line.match_indices("](")
        .filter_map(|(index, _)| {
            let open = line.get(..index).and_then(|before| before.rfind('['));
            let after = line.get(index.saturating_add(2)..);
            open.zip(after).and_then(|(open, after)| {
                let label = line.get(open.saturating_add(1)..index).unwrap_or_default();
                after
                    .find(')')
                    .and_then(|close| after.get(..close))
                    .map(|href| (label.to_string(), destination(href)))
            })
        })
        .filter(|(_, href)| !href.is_empty())
        .collect()
}
fn resolve(href: &str, document_path: &str, index: &RootIndex<'_>, origin: Origin<'_>, line: usize) -> (LinkTarget, Option<Diagnostic>) {
    let scheme = href.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty()
            && scheme
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || "+.-".contains(character))
    });
    let (location, fragment) = href
        .split_once('#')
        .map(|(location, fragment)| (location, Some(fragment)))
        .unwrap_or((href, None));
    let location = location.split_once('?').map(|(path, _)| path).unwrap_or(location);
    let decoded = urlencoding::decode(location)
        .map(|value| value.into_owned())
        .unwrap_or_else(|_| location.to_string());
    let anchor = fragment.filter(|fragment| !fragment.is_empty()).map(ToString::to_string);
    let root_prefix = format!("{}/", index.root);
    let report = |code: DiagnosticCode, message: String| Some(origin.report(code, Severity::Warning, Some(line), message));
    let unsafe_link = |message: &str| (LinkTarget::Unsafe, report(DiagnosticCode::UnsafeLink, format!("Link `{href}` {message}")));
    match () {
        | () if scheme || href.starts_with("//") => (LinkTarget::External { url: href.to_string() }, None),
        | () if decoded.is_empty() => {
            let path = document_path.strip_prefix(&root_prefix).unwrap_or(document_path);
            let id = Id::new(index.bucket, index.root, path);
            (LinkTarget::Plan { id, anchor }, None)
        }
        | () if decoded.starts_with('/') || decoded.starts_with('\\') => unsafe_link("is absolute"),
        | () => match join(bucket_parent(document_path), &decoded) {
            | None => unsafe_link("escapes its bucket"),
            | Some(target) => match target.strip_prefix(&root_prefix).map(ToString::to_string) {
                | Some(path) if index.plans.contains(&path) => {
                    let id = Id::new(index.bucket, index.root, &path);
                    (LinkTarget::Plan { id, anchor }, None)
                }
                | Some(path) if index.documents.contains(&path) => (LinkTarget::Document { path }, None),
                | Some(path) if index.assets.contains(&path) => (LinkTarget::Asset { path }, None),
                | Some(path) if MimeType::from(path.as_str()).is_viewable_asset() => (
                    LinkTarget::Unresolved,
                    report(DiagnosticCode::MissingAsset, format!("Asset `{href}` was not supplied")),
                ),
                | Some(path) if index.bucket_paths.contains(target.as_str()) => (LinkTarget::Document { path }, None),
                | Some(_) => (
                    LinkTarget::Unresolved,
                    report(DiagnosticCode::UnresolvedLink, format!("Link `{href}` targets no supplied file")),
                ),
                | None => (LinkTarget::Project { path: target }, None),
            },
        },
    }
}
