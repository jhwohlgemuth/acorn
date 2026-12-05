//! Reviewed metadata lookup for identifiers from discovery reports.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use acorn_schema::pid::{Identifier, PID};
use alloc::collections::BTreeSet;
use dioxus::prelude::*;
use serde_json::{json, Value};

fn identifiers(text: &str) -> Vec<Identifier> {
    let found = Identifier::find_all(text);
    let local = found
        .iter()
        .filter(|identifier| identifier.kind == PID::URN)
        .map(|identifier| identifier.value.to_ascii_lowercase())
        .collect::<Vec<_>>();
    found
        .into_iter()
        .filter(|identifier| {
            matches!(
                identifier.kind,
                PID::DOI | PID::Arxiv | PID::Handle | PID::ISNI | PID::ORCID | PID::RAID | PID::ROR | PID::SWHID
            )
        })
        .filter(|identifier| {
            let value = identifier.value.to_ascii_lowercase();
            !local.iter().any(|urn| urn.contains(&value))
        })
        .filter_map(|identifier| identifier.normalized())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
fn report_values(value: &Value) -> Vec<String> {
    match value {
        | Value::Array(values) => values.iter().flat_map(report_values).collect(),
        | Value::Object(values) => values
            .iter()
            .flat_map(|(key, value)| {
                if matches!(key.as_str(), "identifier" | "doi" | "ror" | "swhid" | "arxiv" | "orcid" | "isni" | "raid") {
                    value
                        .as_str()
                        .map(
                            |text| match (key.as_str(), values.get("identifier_type").and_then(Value::as_str).map(PID::from)) {
                                | ("identifier", Some(PID::Handle)) => format!("hdl:{text}"),
                                | ("identifier", Some(PID::ISNI)) | ("isni", _) => {
                                    format!("https://isni.org/isni/{}", text.trim_start_matches("https://isni.org/isni/"))
                                }
                                | ("identifier", Some(PID::ORCID)) | ("orcid", _) => {
                                    format!("https://orcid.org/{}", text.trim_start_matches("https://orcid.org/"))
                                }
                                | ("identifier", Some(PID::RAID)) => format!("https://raid.org/{text}"),
                                | _ => text.to_string(),
                            },
                        )
                        .into_iter()
                        .collect()
                } else {
                    report_values(value)
                }
            })
            .collect(),
        | _ => Vec::new(),
    }
}
fn urns(text: &str) -> Vec<Identifier> {
    Identifier::find_all(text)
        .into_iter()
        .filter(|identifier| identifier.kind == PID::URN)
        .filter_map(|identifier| identifier.normalized())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
#[component]
pub(super) fn ResolveIdentifiers(report: Option<Value>) -> Element {
    let mut text = use_signal(String::new);
    let mut consent = use_signal(String::new);
    let mut profile = use_signal(|| "default".to_string());
    let mut raid_profile = use_signal(|| "default".to_string());
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut result = use_signal(|| None::<(String, Value)>);
    let selected = identifiers(&text());
    let local_urns = urns(&text());
    let needs_orcid = selected.iter().any(|identifier| identifier.kind == PID::ORCID);
    let orcid_profile = needs_orcid.then_some(profile());
    let needs_raid = selected.iter().any(|identifier| identifier.kind == PID::RAID);
    let selected_raid_profile = needs_raid.then_some(raid_profile());
    let identity = json!({"identifiers":selected,"orcid_profile":orcid_profile,"raid_profile":selected_raid_profile}).to_string();
    let confirmed = consent() == identity;
    let report_text = report
        .as_ref()
        .map(|value| report_values(value).join("\n"))
        .filter(|text| !text.is_empty() && text.len() <= 32768);
    rsx! {
        details {class:"settings-section",
            summary {Icon { name: "link" } "Resolve identifiers"}
            p {"Paste identifiers or extract them from this report, then review the list below. Only those identifiers are sent: DOI/arXiv to CiteAs, Handles to the Handle proxy, ROR to the ROR API and SWHIDs to Software Heritage and ISNIs to the public ISNI registry. Use full ORCID/ISNI URLs to avoid ambiguous numeric identifiers. ORCID and RAiD use protected profiles for pub.orcid.org and api.raid.org respectively. Other identifier types require the CLI. No database admission or document modification occurs."}
            if let Some(report_text)=report_text {
                button {disabled:busy(),onclick:move |_|{text.set(report_text.clone());consent.set(String::new());result.set(None);},"Use report identifiers"}
            }
            label {"Identifiers" textarea {value:text(),maxlength:"32768",rows:"4",disabled:busy(),placeholder:"10.1234/example",oninput:move|event|{text.set(event.value());consent.set(String::new());}}}
            p {"{selected.len()} supported, distinct identifiers · maximum 20 per request"}
            ul {for identifier in &selected {li {"{identifier.kind}: {identifier.value}"}}}
            if !local_urns.is_empty() {p {class:"small muted","{local_urns.len()} URN value(s) remain local discovery evidence and are excluded from reviewed network resolution."}}
            if needs_orcid {label {"ORCID profile" input {value:profile(),maxlength:"64",disabled:busy(),oninput:move|event|{profile.set(event.value());consent.set(String::new());}}}p {"Save the token as an Endpoint credential for https://pub.orcid.org. The token stays native."}}
            if needs_raid {label {"RAiD profile" input {value:raid_profile(),maxlength:"64",disabled:busy(),oninput:move|event|{raid_profile.set(event.value());consent.set(String::new());}}}p {"Save the token as an Endpoint credential for https://api.raid.org. Custom RAiD service points require the CLI."}}
            ToggleField {label:"Allow lookup of exactly these identifiers",checked:confirmed,disabled:busy()||selected.is_empty()||selected.len()>20,onchange:{let identity=identity.clone();move|allow:bool|consent.set(if allow{identity.clone()}else{String::new()})}}
            button {disabled:busy()||!confirmed||selected.is_empty()||selected.len()>20,onclick:{let selected=selected.clone();let identity=identity.clone();move |_|{
                if consent()==identity {
                    let selected=selected.clone();let identity=identity.clone();let request=json!({"kind":"resolve","request":{"consent":true,"offline":false,"identifiers":selected,"orcid_profile":orcid_profile,"raid_profile":selected_raid_profile}});
                    busy.set(true);error.set(String::new());result.set(None);consent.set(String::new());
                    spawn(async move {match script::run_desktop_local(&request).await {Ok(value)=>result.set(Some((identity,value))),Err(why)=>error.set(why)}busy.set(false);});
                }
            }},"Resolve reviewed identifiers"}
            if busy(){p {role:"status","Resolving identifiers…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel resolution"}}
            if let Some((bound,value))=result(){if bound==identity{
                super::drafts::Drafts {report:value.clone()}
                p {"Inspect each identifier’s resolution status. A returned report may include provider failures."}
                CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy resolution report"}
                button {onclick:move |_|script::download_result(&serde_json::to_string_pretty(&value).unwrap_or_default(),"identifier-resolution.json","application/json"),"Save resolution report…"}
            }else{p {role:"status","Identifiers changed. Review and resolve the current list."}}}
            if !error().is_empty(){p {role:"alert","{error}"}}
        }
    }
}

#[cfg(test)]
mod tests;
