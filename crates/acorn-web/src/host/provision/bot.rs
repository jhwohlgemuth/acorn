//! Exact reviewed Docker bot deployment with protected credentials and native paths.
use crate::{
    abbreviation::Abbreviated,
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(in crate::host) fn Bot() -> Element {
    let mut origin = use_signal(|| "https://code.ornl.gov".to_string());
    let mut project = use_signal(String::new);
    let mut profile = use_signal(|| "default".to_string());
    let mut observation = use_signal(|| "default".to_string());
    let mut observation_origin = use_signal(String::new);
    let mut context = use_signal(String::new);
    let mut image = use_signal(String::new);
    let mut event_source = use_signal(|| "poll".to_string());
    let mut webhook_origin = use_signal(String::new);
    let mut webhook_profile = use_signal(|| "webhook".to_string());
    let mut signing_profile = use_signal(|| "webhook-signing".to_string());
    let mut register = use_signal(|| false);
    let mut name = use_signal(|| "acorn-bot".to_string());
    let mut port = use_signal(|| "3000".to_string());
    let mut interval = use_signal(|| "30".to_string());
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut consent = use_signal(String::new);
    let mut plan = use_signal(|| None::<(String, Value)>);
    let mut managed = use_signal(Vec::<Value>::new);
    let mut control_result = use_signal(|| None::<Value>);
    let mut receipt = use_signal(|| None::<Value>);
    let settings = json!({"context":(!context().trim().is_empty()).then(||context().trim().to_string()),"observation_origin":(!observation_origin().trim().is_empty()).then(||observation_origin().trim().to_string()),"event_source":event_source(),"webhook":(event_source()!="poll").then(||json!({"origin":webhook_origin(),"profile":webhook_profile(),"signing_profile":signing_profile(),"register":register()})),"image":image(),"name":name(),"origin":origin(),"profile":profile(),"observation_profile":observation(),"project":project().parse::<u64>().unwrap_or_default(),"port":port().parse::<u16>().unwrap_or_default(),"interval":interval().parse::<u64>().unwrap_or_default()});
    let identity = settings.to_string();
    let current = plan().filter(|(key, _)| key == &identity);
    rsx! {
        details {class:"desktop-section settings-section",open:true,
            summary {class:"settings-section-summary",h2 {Icon { name: "bot" } "Persistent GitLab bot"}}
            p {Abbreviated { text: "Review a trusted ACORN image and JSON configuration before creating a Docker bot for one project. Select polling, authenticated webhooks or hybrid delivery. The listener binds only to 127.0.0.1 on the Docker host. Remote contexts stage a verified configuration volume. Access requires your HTTPS proxy or SSH forwarding; ACORN does not configure DNS, TLS or a tunnel." }}
            p {"Save the GitLab token for the exact origin/profile in Protected credentials. Generate a separate Endpoint token for http://127.0.0.1:<port> and the observation profile. Tokens stay native until passed to Docker; Docker administrators can inspect container credentials."}
            label {"GitLab origin" input {value:origin(),disabled:busy(),maxlength:"512",oninput:move|event|{origin.set(event.value());consent.set(String::new());}}}
            label {"Project ID" input {value:project(),disabled:busy(),maxlength:"20",oninput:move|event|{project.set(event.value());consent.set(String::new());}}}
            label {"GitLab profile" input {value:profile(),disabled:busy(),maxlength:"64",oninput:move|event|{profile.set(event.value());consent.set(String::new());}}}
            label {"Observation profile" input {value:observation(),disabled:busy(),maxlength:"64",oninput:move|event|{observation.set(event.value());consent.set(String::new());}}}
            label {"Observation HTTPS origin (optional)" input {value:observation_origin(),disabled:busy(),maxlength:"512",placeholder:"Leave blank for loopback or SSH forwarding",oninput:move|event|{observation_origin.set(event.value());consent.set(String::new());}}}
            label {"Docker context (optional)" input {value:context(),disabled:busy(),maxlength:"128",placeholder:"Leave blank for the local default target",oninput:move|event|{context.set(event.value());consent.set(String::new());}}}
            label {"Container and directory name" input {value:name(),disabled:busy(),maxlength:"40",oninput:move|event|{name.set(event.value());consent.set(String::new());}}}
            label {Abbreviated { text: "ACORN image at SHA-256 digest" } input {value:image(),disabled:busy(),maxlength:"330",oninput:move|event|{image.set(event.value());consent.set(String::new());}}}
            label {"Observation port" input {value:port(),disabled:busy(),maxlength:"5",oninput:move|event|{port.set(event.value());consent.set(String::new());}}}
            label {"Poll interval (seconds)" input {value:interval(),disabled:busy(),maxlength:"4",oninput:move|event|{interval.set(event.value());consent.set(String::new());}}}
            ChoiceField {label:"Event delivery",value:event_source(),disabled:busy(),choices:vec![("poll".into(),"Polling".into(),""),("webhook".into(),"Webhooks".into(),""),("hybrid".into(),"Hybrid".into(),"")],width:100,widths:Vec::new(),onchange:move|value|{event_source.set(value);consent.set(String::new());}}
            if event_source()!="poll" {
                label {"HTTPS receiver origin" input {value:webhook_origin(),maxlength:"512",disabled:busy(),placeholder:"https://bot.example.org",oninput:move|event|{webhook_origin.set(event.value());consent.set(String::new());}}}
                label {"Webhook token profile" input {value:webhook_profile(),maxlength:"64",disabled:busy(),oninput:move|event|{webhook_profile.set(event.value());consent.set(String::new());}}}
                label {"Signing secret profile" input {value:signing_profile(),maxlength:"64",disabled:busy(),oninput:move|event|{signing_profile.set(event.value());consent.set(String::new());}}}
                p {"Store distinct Endpoint credentials for the receiver origin. The signing secret must encode at least 32 bytes in base64, optionally prefixed whsec_. Route /webhooks/gitlab to this loopback port. Both secrets are passed to Docker and may be used to register the project webhook."}
                ToggleField {label:"Register or update the project webhook on startup",checked:register(),disabled:busy(),onchange:move|value|{register.set(value);consent.set(String::new());}}
            }

            p {"Use registry/repository@sha256:<digest> for an image you trust to receive these credentials. Select the bot configuration, then a parent folder for a new permanent directory. Preview only reads local settings, including the selected Docker context; it does not contact the Docker host or GitLab."}
            button {disabled:busy(),onclick:{let settings=settings.clone();let identity=identity.clone();move |_|{
                let request=json!({"action":"preview","settings":settings});let identity=identity.clone();busy.set(true);error.set(String::new());message.set(String::new());plan.set(None);receipt.set(None);consent.set(String::new());
                spawn(async move {match script::desktop_provision_bot(&request).await{
                    Ok(Some(value))=>plan.set(Some((identity,value))),Ok(None)=>message.set("Selection cancelled.".into()),Err(why)=>error.set(why),
                }busy.set(false);});
            }},"Select configuration and preview setup…"}
            if let Some((_,value))=current {
                if let Some(review)=value.get("review").and_then(Value::as_str){
                    CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy bot deployment plan"}
                    p {Abbreviated { text: "The bot persists after ACORN closes. Its trusted image and configuration may perform remote mutations through their handlers. Creation may download the image and leaves a permanent configuration snapshot and creates or reuses the displayed state volume. Cancellation cannot undo completed changes; inspect Docker before retrying a failed attempt." }}
                    ToggleField {label:"Authorize this image, configuration, credentials and persistent bot",checked:consent()==review,disabled:busy(),onchange:{let review=review.to_string();move|allow:bool|consent.set(if allow{review.clone()}else{String::new()})}}
                    button {disabled:busy()||consent()!=review,onclick:{let review=review.to_string();move |_|{
                        if consent()==review {let request=json!({"action":"apply","review":review,"consent":true});busy.set(true);error.set(String::new());message.set(String::new());plan.set(None);consent.set(String::new());
                            spawn(async move {match script::desktop_provision_bot(&request).await{Ok(Some(value))=>{receipt.set(Some(value));if let Ok(Some(value))=script::desktop_provision_bot(&json!({"action":"list"})).await{managed.set(value.as_array().cloned().unwrap_or_default());}},Ok(None)=>error.set("No creation receipt returned; inspect Docker before retrying.".into()),Err(why)=>error.set(why)}busy.set(false);});
                        }
                    }},"Create persistent bot…"}
                    button {disabled:busy(),onclick:move |_|{
                        busy.set(true);plan.set(None);consent.set(String::new());
                        spawn(async move {if let Err(why)=script::desktop_provision_bot(&json!({"action":"discard"})).await{error.set(why);}busy.set(false);});
                    },"Discard review"}
                }
            }
            if let Some(value)=receipt(){CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy bot creation receipt"}}
            details {summary {Icon { name: "database" } "Bots created in this session"}
                p {Abbreviated { text: "Only exact container IDs verified against the reviewed image and configuration mount are controllable here. Start resumes the existing handlers and refuses a changed configuration snapshot. Stop preserves configuration and state. Closing ACORN leaves bots running; after reopening, use Docker for existing containers." }}
                button {disabled:busy(),onclick:move |_|{
                    busy.set(true);error.set(String::new());
                    spawn(async move {match script::desktop_provision_bot(&json!({"action":"list"})).await{
                        Ok(Some(value))=>managed.set(value.as_array().cloned().unwrap_or_default()),Ok(None)=>managed.set(Vec::new()),Err(why)=>error.set(why),
                    }busy.set(false);});
                },"Refresh managed bots"}
                for bot in managed(){
                    if let Some(id)=bot.get("id").and_then(Value::as_str){
                        div {p {{bot.get("name").and_then(Value::as_str).unwrap_or("Bot")} " — " code {"{id}"}}
                            for operation in ["status","stop","start"]{
                                button {disabled:busy(),onclick:{let id=id.to_string();move |_|{
                                    let request=json!({"action":"control","id":id,"operation":operation,"consent":operation!="status"});busy.set(true);error.set(String::new());control_result.set(None);
                                    spawn(async move {match script::desktop_provision_bot(&request).await{Ok(value)=>control_result.set(value),Err(why)=>error.set(why)}busy.set(false);});
                                }},match operation{"stop"=>"Stop bot","start"=>"Start bot",_=>"Check container status"}}
                            }
                        }
                    }
                }
                if let Some(value)=control_result(){CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy bot container status"}}
            }
            if busy(){p {role:"status","Working on bot setup…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel setup"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
