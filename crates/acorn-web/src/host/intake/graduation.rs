//! Review selected logbook promotions before replacing the native-selected index.
use crate::{
    abbreviation::Abbreviated,
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::Value;

#[component]
pub(super) fn Graduation() -> Element {
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut preview = use_signal(|| None::<Value>);
    let mut selected = use_signal(Vec::<String>::new);
    let mut consent = use_signal(|| None::<u64>);
    let mut receipt = use_signal(|| None::<Value>);
    rsx! {
        details {class:"settings-section",
            summary {Icon { name: "upload" } "Promote logbook entries"}
            p {"Review eligible logbook entries for promotion into canonical project metadata. Select a local research activity index (JSON, JSONC, YAML or ZONF). Inspection stays offline and does not write the index."}
            button {disabled:busy(),onclick:move |_|{
                busy.set(true);error.set(String::new());message.set(String::new());preview.set(None);receipt.set(None);selected.set(Vec::new());consent.set(None);
                spawn(async move{match script::desktop_inspect_graduation().await{
                    Ok(Some(value))=>{selected.set(value.pointer("/review/accepted").and_then(Value::as_array).map(|ids|ids.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default());preview.set(Some(value));},
                    Ok(None)=>message.set("Index selection cancelled.".into()),Err(why)=>error.set(why),
                }busy.set(false);});
            },"Select index and inspect…"}
            if let Some(value)=preview(){
                p {"Index: "code {{value.pointer("/review/index").and_then(Value::as_str).unwrap_or_default()}}}
                if let (Some(id),Some(candidates))=(value.get("id").and_then(Value::as_u64),value.pointer("/review/candidates").and_then(Value::as_array)){
                    if let Some(reason)=value.pointer("/review/conflict").and_then(Value::as_str){p {role:"alert","{reason}"}}
                    if candidates.is_empty(){p {"No eligible entries are available for promotion."}}
                    for (position,candidate) in candidates.iter().enumerate(){
                        if let Some(entry)=candidate.get("entryIdentifier").and_then(Value::as_str){
                            fieldset {class:"card",key:"{position}-{entry}",
                                legend {"{entry}"}
                                ToggleField {label:"Promote this entry",checked:selected().iter().any(|id|id==entry),disabled:busy()||candidate.get("conflict").is_some(),onchange:{let entry=entry.to_string();move|allow:bool|{
                                    let mut values=selected();values.retain(|id|id!=&entry);if allow{values.push(entry.clone());}selected.set(values);consent.set(None);
                                }}}
                                p {"Target: "code {{candidate.get("target").and_then(Value::as_str).unwrap_or_default()}}}
                                p {{candidate.get("value").and_then(Value::as_str).unwrap_or_default()}}
                                if let Some(reason)=candidate.get("conflict").and_then(Value::as_str){p {role:"note","Cannot be promoted: {reason}. Correct the entry or the index, then inspect again."}}
                            }
                        }
                    }
                    button {disabled:busy()||selected().is_empty(),onclick:move |_|{
                        let accepted=selected();busy.set(true);error.set(String::new());message.set(String::new());consent.set(None);
                        spawn(async move{match script::desktop_review_graduation(id,&accepted).await{Ok(value)=>preview.set(Some(value)),Err(why)=>error.set(why)}busy.set(false);});
                    },"Review selected promotions"}
                    if value.pointer("/review/accepted").and_then(Value::as_array).is_some_and(|ids|ids.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>()==selected())&&!selected().is_empty(){
                        details {summary {Icon { name: "upload" } "Exact proposal and source evidence"}CodeBlock {text:serde_json::to_string_pretty(value.get("review").unwrap_or(&Value::Null)).unwrap_or_default(),language:"json",label:"Copy promotion review"}}
                        p {Abbreviated { text: "Applying updates the selected canonical fields, archives the accepted source entries and reserializes this index. ACORN retains a digest-named graduation backup beside it and refuses a changed source. The backup is not an automatic rollback." }}
                        ToggleField {label:"Apply these reviewed promotions to this index",checked:consent()==Some(id),disabled:busy(),onchange:move|allow:bool|consent.set(if allow{Some(id)}else{None})}
                        button {disabled:busy()||consent()!=Some(id),onclick:move |_|{
                            busy.set(true);error.set(String::new());message.set(String::new());consent.set(None);preview.set(None);selected.set(Vec::new());
                            spawn(async move{match script::desktop_apply_graduation(id).await{Ok(value)=>{receipt.set(Some(value));message.set("Selected promotions applied. Inspect again before making further changes.".into());},Err(why)=>error.set(why)}busy.set(false);});
                        },"Apply reviewed promotions"}
                    }else if !selected().is_empty(){p {role:"status","Selection changed. Review the selected promotions before applying."}}
                }
            }
            if let Some(value)=receipt(){
                CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy promotion receipt"}
                button {disabled:busy(),onclick:{let text=serde_json::to_string_pretty(&value).unwrap_or_default();move |_|script::download_result(&text,"promotion-receipt.json","application/json")},"Save receipt…"}
            }
            p {"Limits: 10 MiB source, 1 MiB review and two minutes per operation. Cancellation can occur after replacement; inspect the index and backup before retrying. No network, inference or callbacks are used."}
            if busy(){p {role:"status","Processing logbook promotions…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel promotion request"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
