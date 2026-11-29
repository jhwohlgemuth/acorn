//! Masked, explicitly scoped native credential management.
use crate::script;
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Credentials() -> Element {
    let mut busy = use_signal(|| false);
    let mut consent = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut kind = use_signal(|| "github".to_string());
    let mut message = use_signal(String::new);
    let mut origin = use_signal(|| "https://github.com".to_string());
    let mut profile = use_signal(|| "default".to_string());
    let mut secret = use_signal(String::new);
    let mut status = use_signal(|| None::<(String, Value)>);
    let scope = json!({"kind":kind(),"origin":origin(),"profile":profile()});
    let identity = scope.to_string();
    let stored = status().is_some_and(|(key, value)| key == identity && value.get("stored").and_then(Value::as_bool) == Some(true));
    let checked = status().is_some_and(|(key, _)| key == identity);
    rsx! {
        h2 { "Protected credentials" }
        p { "Save a credential in your operating system’s protected store. Its provider or agent, origin and profile name define where it belongs. Oakley can use Endpoint credentials with the exact same origin and profile. Installed ACP agents use their native authentication; other saved credential types are not yet connected to operations." }
        label { "Provider or agent" select { "aria-label": "Credential provider", value: kind(), disabled: busy(), onchange: move |event| {
            let value = event.value();
            origin.set(match value.as_str() {"github" => "https://github.com", "gitlab" => "https://gitlab.com", "claude" => "https://api.anthropic.com", "codex" => "https://api.openai.com", _ => ""}.into());
            kind.set(value); secret.set(String::new()); consent.set(false); message.set(String::new()); error.set(String::new());
        },
            option { value: "github", "GitHub" } option { value: "gitlab", "GitLab" }
            option { value: "claude", "Claude" } option { value: "codex", "Codex" } option { value: "opencode", "OpenCode" }
            option { value: "daemon", "Daemon" } option { value: "endpoint", "Endpoint" }
        } }
        label { "Origin" input { "aria-label": "Credential origin", value: origin(), disabled: busy(), maxlength: "512", placeholder: "https://service.example", oninput: move |event| {origin.set(event.value()); consent.set(false); secret.set(String::new()); message.set(String::new());} } }
        label { "Profile" input { "aria-label": "Credential profile", value: profile(), disabled: busy(), maxlength: "64", oninput: move |event| {profile.set(event.value()); consent.set(false); secret.set(String::new()); message.set(String::new());} } }
        p { "Use an HTTPS origin without a path. Local service profiles may use loopback HTTP. Profile names use letters, digits, hyphens or underscores." }
        button { disabled: busy(), onclick: {
            let scope = scope.clone(); let identity = identity.clone();
            move |_| { let scope=scope.clone(); let identity=identity.clone(); busy.set(true); error.set(String::new()); message.set(String::new());
                spawn(async move {
                    match script::desktop_credential_status(&scope).await {Ok(value) => status.set(Some((identity,value))), Err(why) => {status.set(None); error.set(why);}}
                    busy.set(false);
                });
            }
        }, "Check credential status" }
        if checked { p { role: "status", if stored { "A protected credential is stored for this scope." } else { "No protected credential is stored for this scope." } } }
        label { "Credential" input { r#type: "password", "aria-label": "Protected credential", autocomplete: "off", spellcheck: "false", value: secret(), disabled: busy(), maxlength: "8192", oninput: move |event| {secret.set(event.value()); consent.set(false);} } }
        label { input { r#type: "checkbox", checked: consent(), disabled: busy(), onchange: move |event| consent.set(event.checked()) } "Store or replace this credential for the displayed provider, origin and profile" }
        button { disabled: busy() || secret().is_empty() || !consent(), onclick: {
            let scope=scope.clone(); let identity=identity.clone();
            move |_| { let request=json!({"scope":scope,"secret":secret(),"consent":consent()}); let identity=identity.clone();
                secret.set(String::new()); consent.set(false); busy.set(true); error.set(String::new()); message.set(String::new());
                spawn(async move {
                    match script::save_desktop_credential(&request).await {Ok(value) => {status.set(Some((identity,value))); message.set("Credential saved in the protected store.".into());}, Err(why) => {status.set(None); error.set(why);}}
                    busy.set(false);
                });
            }
        }, "Save or replace credential" }
        button { disabled: busy() || !stored, onclick: {
            let scope=scope.clone(); let identity=identity.clone();
            move |_| {let scope=scope.clone(); let identity=identity.clone(); secret.set(String::new()); consent.set(false); busy.set(true); error.set(String::new()); message.set(String::new());
                spawn(async move {
                    match script::delete_desktop_credential(&scope).await {Ok(value) => {status.set(Some((identity,value))); message.set("Credential deleted from the protected store.".into());}, Err(why) => error.set(why)}
                    busy.set(false);
                });
            }
        }, "Delete credential" }
        if busy() { p { role: "status", "Contacting the protected store…" } }
        if !error().is_empty() { p { role: "alert", "{error}" } }
        if !message().is_empty() { p { role: "status", "{message}" } }
    }
}
