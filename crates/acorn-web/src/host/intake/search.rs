//! Public DOE CODE search pages without automatic candidate admission.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Search() -> Element {
    let mut query = use_signal(String::new);
    let mut organization = use_signal(String::new);
    let mut view = use_signal(|| "projects".to_string());
    let mut offset = use_signal(|| 0u32);
    let mut consent = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut result = use_signal(|| None::<(String, Value)>);
    let identity = json!([query(), organization(), view()]).to_string();
    let has_current = result().is_some_and(|(key, _)| key == identity);
    rsx! {
        details {class:"settings-section",
            summary {Icon { name: "search" } "Search DOE CODE"}
            p {"Search public software projects, people or credited organizations through OSTI. Each request reads one page of up to 20 source projects. Searches share the displayed query and organization filter with DOE CODE; no saved credentials or database admission are used."}
            label {"Search terms" input {value:query(),maxlength:"256",disabled:busy(),oninput:move|event|{query.set(event.value());offset.set(0);consent.set(String::new());}}}
            label {"Organization (optional)" input {value:organization(),maxlength:"256",disabled:busy(),placeholder:"Oak Ridge National Laboratory",oninput:move|event|{organization.set(event.value());offset.set(0);consent.set(String::new());}}}
            ChoiceField {label:"Results",value:view(),disabled:busy(),choices:vec![("projects".into(),"Projects".into(),""),("people".into(),"People".into(),""),("organizations".into(),"Organizations".into(),"")],width:100,widths:Vec::new(),onchange:move|value|{view.set(value);offset.set(0);consent.set(String::new());}}
            ToggleField {label:"Allow this search and manually requested pages",checked:consent()==identity,disabled:busy(),onchange:{let identity=identity.clone();move|allow:bool|consent.set(if allow{identity.clone()}else{String::new()})}}
            div {class:"actions",
                for action in ["search","previous","next"]{
                    button {disabled:busy()||query().trim().is_empty()||consent()!=identity||(action=="previous"&&offset()==0)||(action=="next"&&(offset()>=10000||!has_current)),onclick:{let identity=identity.clone();move |_|{
                        if consent()==identity {
                            let page=match action{"previous"=>offset().saturating_sub(20),"next"=>offset().saturating_add(20),_=>0};
                            let request=json!({"kind":"search","request":{"query":query(),"organization":(!organization().trim().is_empty()).then_some(organization()),"view":view(),"offset":page,"consent":true,"offline":false}});let identity=identity.clone();busy.set(true);error.set(String::new());
                            spawn(async move {match script::run_desktop_local(&request).await{
                                Ok(value)=>{offset.set(page);result.set(Some((identity,value)));},Err(why)=>error.set(why),
                            }busy.set(false);});
                        }
                    }},match action{"previous"=>"Previous page","next"=>"Next page",_=>"Search"}}
                }
            }
            if let Some((key,value))=result(){if key==identity{
                p {"Source project offset: {offset}. People and organization counts can differ from project counts. An empty page may reflect the selected organization filter."}
                super::drafts::Drafts {report:value.clone()}
                super::resolve::ResolveIdentifiers { report:Some(value.clone()) }
                CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy DOE CODE search report"}
                button {onclick:move |_|script::download_result(&serde_json::to_string_pretty(&value).unwrap_or_default(),"doe-code-search.json","application/json"),"Save search report…"}
            }}
            if busy(){p {role:"status","Searching DOE CODE…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel search"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
        }
    }
}
