//! Data in a form that the caller chose, checked against the caller's own JSON Schema.
//!
//! The caller supplies the schema and its patterns, so both are bounded before they run. Nothing is fetched and nothing is repaired.
use crate::{
    contract::profile::Output,
    provider::{embedded, ReplyForm},
    util::constants::output::{MAX_CHECK_WORK, MAX_PATTERN, MAX_SCHEMA_DEPTH, MAX_SCHEMA_WORK},
};
use acorn_schema::validation::json_size;
use jsonschema::{options, PatternOptions, Validator};
use serde_json::{Map, Value};

/// Keywords whose schemas are for the items or fields of a value, not for the value itself.
const INNER: [&str; 8] = [
    "additionalItems",
    "additionalProperties",
    "contains",
    "items",
    "prefixItems",
    "propertyNames",
    "unevaluatedItems",
    "unevaluatedProperties",
];
/// Keywords that list schemas by name, which are for the fields of a value or only wait for a reference.
const MAPS: [&str; 4] = ["$defs", "definitions", "patternProperties", "properties"];
/// Where a part of a schema stands, and how often one check can reach it.
#[derive(Clone, Copy)]
struct Place<'part> {
    /// The references being followed. Following one of them again adds nothing, because a check remembers its results.
    active: &'part [&'part str],
    /// How often the part is checked.
    checks: usize,
    depth: usize,
    /// Whether the part lists schemas by name, so that its fields are not keywords.
    is_map: bool,
    /// How often the part is asked which fields or items it covers. The validator checks the parts below it again to answer.
    marks: usize,
}
/// Counts the work of checking one value with every reference followed, which bounds the time and the depth of a check.
struct Expansion<'schema> {
    /// Whether a part uses draft 4, in which `id` has the meaning of `$id`.
    has_plain_id: bool,
    root: &'schema Value,
}
/// A caller's schema that compiled and is safe to run.
#[derive(Debug)]
pub(crate) struct Form {
    /// Whether only an object can pass.
    is_object: bool,
    validator: Validator,
    /// The work of checking one value.
    work: usize,
}
impl<'part> Place<'part> {
    /// The whole schema, which is checked once.
    const ROOT: Self = Self {
        active: &[],
        checks: 1,
        depth: 0,
        is_map: false,
        marks: 0,
    };
    /// Return the place of the keyword `name` of the schema `fields` that stands here.
    ///
    /// Every check of a schema with `unevaluatedProperties` or `unevaluatedItems` also asks the parts beside them what they cover.
    fn keyword(self, name: &str, fields: &Map<String, Value>) -> Self {
        let has_rest = ["unevaluatedItems", "unevaluatedProperties"]
            .iter()
            .any(|rest| fields.contains_key(*rest));
        let marks = if has_rest { self.marks.saturating_add(self.checks) } else { self.marks };
        let checks = self.checks.saturating_add(marks);
        let below = Self {
            checks,
            is_map: false,
            marks,
            ..self.below()
        };
        if MAPS.contains(&name) {
            Self {
                checks: self.checks,
                is_map: true,
                marks: 0,
                ..below
            }
        } else if INNER.contains(&name) {
            Self { marks: 0, ..below }
        } else {
            let is_map = name == "dependencies" || name == "dependentSchemas";
            Self { is_map, ..below }
        }
    }
    /// Return the place of a part listed here.
    fn below(self) -> Self {
        Self {
            depth: self.depth.saturating_add(1),
            is_map: false,
            ..self
        }
    }
}
impl<'schema> Expansion<'schema> {
    /// Return what is left of `budget` after visiting `part`, or nothing when it runs out, goes too deep or cannot follow a reference.
    fn visit(&self, part: &Value, place: Place<'_>, budget: usize) -> Option<usize> {
        let cost = place.checks.saturating_add(place.marks);
        let left = budget.checked_sub(cost).filter(|_| place.depth < MAX_SCHEMA_DEPTH);
        let is_base = |name: &str| name == "$id" || (name == "id" && self.has_plain_id);
        let field = |left: usize, name: &str, value: &Value, place: Place<'_>| match (name, value) {
            | (name, Value::String(_)) if is_base(name) && !core::ptr::eq(part, self.root) => None,
            | ("$ref" | "$dynamicRef" | "$recursiveRef", Value::String(reference)) => self.follow(reference, place, left),
            | _ => self.visit(value, place, left),
        };
        match part {
            | Value::Array(items) => left.and_then(|left| items.iter().try_fold(left, |left, item| self.visit(item, place.below(), left))),
            | Value::Object(fields) => {
                let inner = |name: &str| if place.is_map { place.below() } else { place.keyword(name, fields) };
                let visited = |left: usize, (name, value): (&String, &Value)| field(left, name, value, inner(name));
                left.and_then(|left| fields.iter().try_fold(left, visited))
            }
            | Value::Bool(_) | Value::Null | Value::Number(_) | Value::String(_) => left,
        }
    }
    fn follow(&self, reference: &str, place: Place<'_>, budget: usize) -> Option<usize> {
        let found = reference.strip_prefix('#').and_then(|target| match target {
            | "" => Some(self.root),
            | pointer if pointer.starts_with('/') => self.root.pointer(pointer),
            | name => anchored(self.root, name),
        });
        found.and_then(|target| {
            if place.active.contains(&reference) {
                Some(budget)
            } else {
                let active = place.active.iter().copied().chain([reference]).collect::<Vec<_>>();
                let followed = Place {
                    active: &active,
                    is_map: false,
                    ..place
                };
                self.visit(target, followed, budget)
            }
        })
    }
    fn new(root: &'schema Value) -> Self {
        Self {
            has_plain_id: has_draft_4(root),
            root,
        }
    }
    /// Return the work of one check, or nothing when the schema is unsafe to run.
    fn work(&self) -> Option<usize> {
        let left = self.visit(self.root, Place::ROOT, MAX_SCHEMA_WORK);
        left.map(|left| MAX_SCHEMA_WORK.saturating_sub(left))
    }
}
impl Form {
    /// Compile the caller's schema, or return nothing when it is unusable or unsafe to run.
    pub(crate) fn new(output: &Output) -> Option<Self> {
        let schema = Value::Object(output.schema.clone());
        let compiled = Expansion::new(&schema).work().and_then(|work| {
            let patterns = PatternOptions::regex().size_limit(MAX_PATTERN);
            let validator = options().with_pattern_options(patterns).build(&schema).ok();
            validator.map(|validator| (validator, work))
        });
        compiled.map(|(validator, work)| {
            let only = output.schema.get("type");
            let is_object = only.is_some_and(|only| only == "object" || only.as_array().is_some_and(|only| only.iter().all(|kind| kind == "object")));
            Self { is_object, validator, work }
        })
    }
    /// Read a model's reply as data that passes the schema and takes at most `limit` bytes.
    ///
    /// Data that is too large, or has too many values for a schema of this size, is refused before it is checked.
    ///
    /// Only an object is looked for inside other text. Any other value must be the whole reply or the whole of one code fence, because a part
    /// of it could pass by accident.
    pub(crate) fn read(&self, content: &str, limit: usize) -> Option<Value> {
        let parse = |text: &str| serde_json::from_str::<Value>(text).ok();
        let whole = parse(content).or_else(|| fenced(content).and_then(parse));
        let data = whole.or_else(|| self.is_object.then(|| embedded(content, Value::is_object)).flatten());
        let is_bounded = |data: &Value| json_size(data) <= limit && count(data).saturating_mul(self.work) <= MAX_CHECK_WORK;
        data.filter(|data| is_bounded(data) && self.validator.is_valid(data))
    }
    /// The form to ask a model for.
    pub(crate) const fn reply_form(&self) -> ReplyForm {
        if self.is_object {
            ReplyForm::Object
        } else {
            ReplyForm::Value
        }
    }
}
/// Find the part of a schema that carries an anchor.
fn anchored<'schema>(part: &'schema Value, name: &str) -> Option<&'schema Value> {
    match part {
        | Value::Array(items) => items.iter().find_map(|item| anchored(item, name)),
        | Value::Object(fields) => {
            let is_named = ["$anchor", "$dynamicAnchor"]
                .iter()
                .any(|key| fields.get(*key).is_some_and(|anchor| anchor == name));
            is_named
                .then_some(part)
                .or_else(|| fields.values().find_map(|value| anchored(value, name)))
        }
        | Value::Bool(_) | Value::Null | Value::Number(_) | Value::String(_) => None,
    }
}
/// Count the values in `data`, itself included.
fn count(data: &Value) -> usize {
    let inner = match data {
        | Value::Array(items) => items.iter().map(count).sum(),
        | Value::Object(fields) => fields.values().map(count).sum(),
        | Value::Bool(_) | Value::Null | Value::Number(_) | Value::String(_) => 0_usize,
    };
    inner.saturating_add(1)
}
/// Return the contents of the code fence that makes up the whole of `content`.
pub(crate) fn fenced(content: &str) -> Option<&str> {
    let inside = content.trim().strip_prefix("```").and_then(|rest| rest.strip_suffix("```"));
    inside.and_then(|inside| inside.split_once('\n')).map(|(_, body)| body)
}
/// Whether any part of a schema says that it uses draft 4.
fn has_draft_4(part: &Value) -> bool {
    match part {
        | Value::Array(items) => items.iter().any(has_draft_4),
        | Value::Object(fields) => {
            let named = fields.get("$schema").and_then(Value::as_str);
            named.is_some_and(|draft| draft.contains("draft-04")) || fields.values().any(has_draft_4)
        }
        | Value::Bool(_) | Value::Null | Value::Number(_) | Value::String(_) => false,
    }
}

#[cfg(test)]
mod tests;
