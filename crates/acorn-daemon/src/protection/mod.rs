//! Owner-only protection checks for daemon files on Windows.
//!
//! Windows exposes file ownership and access through security descriptors rather than Unix mode bits.
//! The daemon reads a descriptor as an SDDL string and accepts it only when its owner is the current user or a trusted system principal and every access-granting entry names such a principal.
use crate::util::constants::protection::{DENY_TYPES, SECURITY_DESCRIPTORS, TRUSTED_OWNERS, TRUSTED_TRUSTEES};
use acorn_core::util::StringExt;

#[cfg(windows)]
pub(crate) mod windows;

/// Kind of object a security descriptor protects.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ObjectKind {
    /// A directory, whose inheritable entries decide the access of files created in it later.
    Container,
    /// A file, which has no children.
    File,
}
/// Owner and discretionary access control list sections of an SDDL security descriptor.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct SecurityDescriptor<'a> {
    /// Discretionary access control list, including its leading flags.
    dacl: Option<&'a str>,
    /// Owner security identifier or alias.
    owner: Option<&'a str>,
}
impl<'a> SecurityDescriptor<'a> {
    /// Whether only `user` and trusted system principals own or can access the protected object.
    ///
    /// A missing owner, a missing or null DACL, and any unrecognized access-granting entry fail closed.
    /// Deny entries never grant access.
    /// Inherit-only entries are ignored for a file, which has no children, but checked for a container, because files created in it later inherit them.
    pub(crate) fn is_owner_only(&self, user: &str, kind: ObjectKind) -> bool {
        let owned = self.owner.is_some_and(|owner| is_principal(owner, user, &TRUSTED_OWNERS));
        let protected = self.dacl.is_some_and(|dacl| {
            let (flags, entries) = dacl.split_once('(').unwrap_or((dacl, ""));
            let defined = !flags.contains("NO_ACCESS_CONTROL");
            defined && entries.split('(').all(|entry| is_trusted_entry(entry, user, kind))
        });
        owned && protected
    }
    /// Read the owner and DACL sections of an SDDL string.
    pub(crate) fn parse(sddl: &'a str) -> Self {
        let markers = sddl
            .char_indices()
            .scan(0_i32, |depth, (index, character)| {
                let change = match character {
                    | '(' => 1,
                    | ')' => -1,
                    | _ => 0,
                };
                *depth = depth.saturating_add(change);
                Some((index, character, *depth))
            })
            .filter(|(index, character, depth)| *character == ':' && *depth == 0 && *index > 0)
            .map(|(index, _, _)| index)
            .collect::<Vec<_>>();
        let sections = markers
            .iter()
            .enumerate()
            .map(|(position, marker)| {
                let end = markers.get(position.saturating_add(1)).map_or(sddl.len(), |next| next.saturating_sub(1));
                let key = sddl.get(marker.saturating_sub(1)..*marker).unwrap_or_default();
                (key, sddl.get(marker.saturating_add(1)..end).unwrap_or_default())
            })
            .collect::<Vec<_>>();
        let section = |name: &str| sections.iter().find(|(key, _)| *key == name).map(|(_, value)| *value);
        Self {
            dacl: section("D"),
            owner: section("O"),
        }
    }
}
/// Whether `principal` is the current user or one of the trusted principals.
fn is_principal(principal: &str, user: &str, trusted: &[&str]) -> bool {
    let current = !user.is_empty() && principal.eq_ignore_ascii_case(user);
    current || trusted.iter().any(|candidate| principal.eq_ignore_ascii_case(candidate))
}
/// Whether one SDDL access control entry is harmless or names a trusted principal.
fn is_trusted_entry(entry: &str, user: &str, kind: ObjectKind) -> bool {
    let body = entry.strip_suffix(')').unwrap_or(entry);
    let fields = body.split(';').collect::<Vec<_>>();
    let entry_type = fields.first().copied().unwrap_or_default();
    let inherit_only = fields.get(1).is_some_and(|flags| flags.as_bytes().chunks(2).any(|flag| flag == b"IO"));
    let ignored = inherit_only && kind == ObjectKind::File;
    let trusted = fields.get(5).is_some_and(|trustee| is_principal(trustee, user, &TRUSTED_TRUSTEES));
    let empty = entry.is_empty();
    empty || DENY_TYPES.contains(&entry_type) || ignored || trusted
}
/// PowerShell script that prints the SDDL of each path, given as UTF-16 code units, one per line.
///
/// Paths are passed as numeric character codes so no path character is interpreted by PowerShell.
/// The script uses only a cmdlet and a property read, so it also runs under Constrained Language Mode.
pub(crate) fn query_script(paths: &[Vec<u16>]) -> String {
    let literals = paths
        .iter()
        .map(|path| {
            let codes = path.iter().map(u16::to_string).collect::<Vec<_>>().join(",");
            format!("(-join [char[]]@({codes}))")
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("& {{\n{}\n}} -Path {literals}", SECURITY_DESCRIPTORS.compact_lines("#"))
}
/// Security identifier in the last field of `whoami /user /fo csv /nh` output.
pub(crate) fn user_from_whoami(output: &str) -> Option<String> {
    output
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .and_then(|line| line.rsplit(',').next())
        .map(|field| field.trim().trim_matches('"').to_string())
        .filter(|sid| sid.starts_with("S-1-") && !sid.contains(char::is_whitespace))
}

#[cfg(test)]
mod tests;
