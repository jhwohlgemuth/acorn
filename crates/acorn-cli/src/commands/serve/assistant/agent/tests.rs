use super::{search_path, withheld_variables, InstalledAgent, MAX_PROCESSES};
use crate::test::agent::{with_fake, FAKE};
use acorn_acre::AssistantAgent;
use acorn_assistant::{Agent, AgentError};
use acorn_core::Untrusted;
use core::{future::Future, time::Duration};
use futures::future::join_all;
use std::{
    env,
    ffi::OsString,
    fs::write,
    path::{Path, PathBuf},
    time::Instant,
};
use tempfile::tempdir;
use tokio::{runtime, time};

fn block_on<T>(future: impl Future<Output = T>) -> T {
    let runtime = runtime::Builder::new_current_thread().enable_all().build();
    runtime.expect("runtime").block_on(future)
}
fn start(agent: AssistantAgent, model: Option<&str>) -> InstalledAgent {
    let installed = InstalledAgent::start(agent, Some(FAKE.1.clone()), model.map(str::to_string), vec!["ACORN_FAKE_SECRET".into()]);
    installed.expect("installed agent")
}

#[test]
fn test_agent_search_path_starts_beside_a_full_path() {
    let folder = tempdir().expect("directory");
    temp_env::with_var("PATH", Some("known"), || {
        let path = search_path(&folder.path().join("claude-agent-acp")).expect("search path");
        assert_eq!(env::split_paths(&path).collect::<Vec<_>>(), [folder.path(), Path::new("known")]);
        assert_eq!(
            search_path(Path::new("claude-agent-acp")),
            None,
            "a command name is already on the search path"
        );
    });
}
#[test]
fn test_agent_variables_from_a_deployment_file_are_withheld() {
    let directory = tempdir().expect("directory");
    write(directory.path().join(".env"), "ACORN_FAKE_TOKEN=token\nANTHROPIC_API_KEY=key\n").expect("deployment file");
    let config = directory.path().join(".acorn.jsonc");
    let withheld = |agent| withheld_variables(agent, Some(&config));
    let [secret, sign_in] = ["ACORN_FAKE_TOKEN", "ANTHROPIC_API_KEY"].map(OsString::from);
    temp_env::with_vars([("ACORN_FAKE_TOKEN", Some("token")), ("ANTHROPIC_API_KEY", Some("key"))], || {
        assert!(withheld(AssistantAgent::Claude).contains(&secret));
        assert!(!withheld(AssistantAgent::Claude).contains(&sign_in), "the agent's own sign-in stays");
        assert!(withheld(AssistantAgent::Codex).contains(&sign_in), "another agent's sign-in does not");
    });
    temp_env::with_var("ACORN_FAKE_TOKEN", Some("set elsewhere"), || {
        assert!(
            !withheld(AssistantAgent::Claude).contains(&secret),
            "the value did not come from the file"
        );
    });
}
#[test]
fn test_installed_agent_answers_for_every_agent() {
    with_fake(&[], || {
        [AssistantAgent::Codex, AssistantAgent::Copilot, AssistantAgent::OpenCode]
            .into_iter()
            .for_each(|agent| {
                let reply = block_on(start(agent, Some("fake-model")).answer("question".to_string()));
                assert_eq!(reply.expect("reply"), Untrusted::new("fake response"));
            });
        let reply = block_on(start(AssistantAgent::Copilot, None).answer("labeled".to_string()));
        assert_eq!(reply.expect("reply"), Untrusted::new("labeled answer"), "Copilot's own notices stay out");
        let reply = block_on(start(AssistantAgent::Copilot, None).answer("only-notices".to_string()));
        assert!(matches!(reply, Err(AgentError::Request)), "a notice is not an answer");
    });
    with_fake(&[("ACORN_FAKE_POLICY", Some("accept"))], || {
        let reply = block_on(start(AssistantAgent::Claude, None).answer("question".to_string()));
        assert_eq!(reply.expect("reply"), Untrusted::new("fake response"));
    });
}
#[test]
fn test_installed_agent_does_not_receive_the_access_bearer() {
    with_fake(&[("ACORN_FAKE_SECRET", Some("access-secret-value"))], || {
        let reply = block_on(start(AssistantAgent::OpenCode, None).answer("shows-secret".to_string()));
        assert_eq!(reply.expect("reply"), Untrusted::new("[]"));
    });
}
#[test]
fn test_installed_agent_ends_with_its_request() {
    let directory = tempdir().expect("directory");
    let path = directory.path().to_str().expect("path").to_string();
    with_fake(&[("ACORN_FAKE_DIRECTORY", Some(&path))], || {
        block_on(async {
            let agent = start(AssistantAgent::OpenCode, None);
            let started = async {
                let began = Instant::now();
                while !directory.path().join("started").exists() && began.elapsed() < Duration::from_secs(20) {
                    time::sleep(Duration::from_millis(10)).await;
                }
            };
            tokio::select! {
                reply = agent.answer("outlives".to_string()) => unreachable!("the agent answered: {reply:?}"),
                () = started => {}
            }
            time::sleep(Duration::from_millis(1500)).await;
        });
    });
    assert!(directory.path().join("started").exists());
    ["agent-outlived", "child-outlived"]
        .into_iter()
        .for_each(|name| assert!(!directory.path().join(name).exists(), "{name} its cancelled request"));
}
#[test]
fn test_installed_agent_explains_failures_without_agent_text() {
    with_fake(&[], || {
        let ask = |model: Option<&str>, prompt: &str| block_on(start(AssistantAgent::OpenCode, model).answer(prompt.to_string()));
        assert!(matches!(ask(Some("invented-model"), "question"), Err(AgentError::Model)));
        assert!(matches!(ask(None, "early-exit"), Err(AgentError::Process)));
        assert!(matches!(ask(None, "cut-off"), Err(AgentError::Truncated)), "half an answer is not one");
        assert!(matches!(ask(None, "uses-a-tool"), Err(AgentError::Tool)));
    });
}
#[test]
fn test_installed_agent_keeps_places_apart_for_apps() {
    with_fake(&[], || {
        block_on(async {
            let oakley = start(AssistantAgent::OpenCode, None);
            let apps = oakley.separate();
            let mut waiting = join_all((0..MAX_PROCESSES).map(|_| apps.answer("hang".to_string())));
            let full = time::timeout(Duration::from_millis(500), &mut waiting).await;
            assert!(full.is_err() && apps.places.available_permits() == 0, "apps use all their places");
            let answered = tokio::select! {
                _ = &mut waiting => None,
                reply = oakley.answer("question".to_string()) => Some(reply),
            };
            let reply = answered.expect("Oakley does not wait for apps");
            assert_eq!(reply.expect("reply"), Untrusted::new("fake response"));
        });
    });
}
#[test]
fn test_installed_agent_must_be_present_and_current() {
    let start = |executable: PathBuf| InstalledAgent::start(AssistantAgent::Codex, Some(executable), None, vec![]);
    let missing = start(PathBuf::from("missing-codex-acp")).expect_err("missing agent").to_string();
    assert!(missing.contains("npm install -g @agentclientprotocol/codex-acp"), "{missing}");
    let outdated = temp_env::with_var_unset("ACORN_FAKE_VERSION", || start(FAKE.1.clone()));
    let outdated = outdated.expect_err("outdated agent").to_string();
    assert!(outdated.contains("must be version 2.17.0 or later"), "{outdated}");
}
