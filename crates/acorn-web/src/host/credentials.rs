//! Masked, explicitly scoped native credential management.
use crate::{
    script,
    ui::{ChoiceField, Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Credentials() -> Element {
    let mut busy = use_signal(|| false);
    let mut consent = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut generation_consent = use_signal(String::new);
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
        details { class: "desktop-section settings-section",
        summary { class: "settings-section-summary", h2 { Icon { name: "shield" } "Protected credentials" } }
        p { "Save a credential in your operating system’s protected store. Its provider or agent, origin and profile name define where it belongs. Oakley can use Endpoint credentials with the exact same origin and profile. Installed ACP agents use their native authentication; Callback URL credentials supply the complete HTTPS callback URL, including its authentication query, to reviewed intake delivery." }
        ChoiceField { label: "Credential provider", value: kind(), disabled: busy(), choices: [("callback", "Callback URL"), ("github", "GitHub"), ("gitlab", "GitLab"), ("claude", "Claude"), ("codex", "Codex"), ("copilot", "GitHub Copilot"), ("opencode", "OpenCode"), ("daemon", "Daemon"), ("endpoint", "Endpoint")].into_iter().map(|(value, label)| (value.into(), label.into(), "")).collect(), width: 85, widths: Vec::new(), onchange: move |value: String| {
            origin.set(match value.as_str() {"copilot" | "github" => "https://github.com", "gitlab" => "https://gitlab.com", "claude" => "https://api.anthropic.com", "codex" => "https://api.openai.com", _ => ""}.into());
            kind.set(value); secret.set(String::new()); consent.set(false); message.set(String::new()); error.set(String::new());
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
        if ["daemon", "endpoint"].contains(&kind().as_str()) {
            p { "Create a new 256-bit service secret directly in the protected store. The secret stays native and an existing credential is never replaced. This does not register a token with an external provider or configure a daemon's token file." }
            ToggleField { label: "Create a secret for this origin and profile", checked: generation_consent() == identity, disabled: busy() || stored, onchange: {
                let identity = identity.clone(); move |allow: bool| generation_consent.set(if allow {identity.clone()} else {String::new()})
            } }
            button { disabled: busy() || stored || generation_consent() != identity, onclick: {
                let scope = scope.clone(); let identity = identity.clone();
                move |_| { let scope = scope.clone(); let identity = identity.clone();
                    busy.set(true); error.set(String::new()); message.set(String::new()); generation_consent.set(String::new()); secret.set(String::new());
                    spawn(async move {
                        match script::generate_desktop_credential(&scope).await {
                            Ok(value) => {status.set(Some((identity, value))); message.set("New service secret created in the protected store.".into());},
                            Err(why) => {status.set(None); error.set(why);},
                        }
                        busy.set(false);
                    });
                }
            }, "Create protected secret" }
        }
        label { "Credential" input { r#type: "password", "aria-label": "Protected credential", autocomplete: "off", spellcheck: "false", value: secret(), disabled: busy(), maxlength: "8192", oninput: move |event| {secret.set(event.value()); consent.set(false);} } }
        ToggleField { label: "Store or replace this credential for the displayed provider, origin and profile", checked: consent(), disabled: busy(), onchange: move |checked: bool| consent.set(checked) }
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
}
