use std::io::{self, BufRead, BufWriter, Write};
use std::thread;
use std::time::Duration;
const CONFIG_OPTIONS: &str = r#"[{"id":"model","name":"Model","category":"model","type":"select","currentValue":"fake-model","options":[{"value":"fake-model","name":"Fake Model"}]}]"#;
/// Message identifier that marks text as part of an answer.
const LABEL: &str = r#","messageId":"answer""#;
fn main() {
    let argument = std::env::args().nth(1).unwrap_or_default();
    match argument.as_str() {
        | "--version" => println!("fake-acp {}", std::env::var("ACORN_FAKE_VERSION").unwrap_or_else(|_| "1.2.3".to_string())),
        | "" | "acp" => serve(""),
        // GitHub Copilot labels the text of its answers.
        | "--acp" => serve(LABEL),
        | "outlive" => outlive("child-outlived"),
        | "fail-version" => {
            eprintln!("version probe failed");
            std::process::exit(7);
        }
        | "slow-version" => {
            thread::sleep(Duration::from_secs(3));
            println!("fake-acp 1.2.3");
        }
        | _ => std::process::exit(2),
    }
}
/// Record that this process was still running after a second.
fn outlive(name: &str) {
    let directory = std::path::PathBuf::from(std::env::var("ACORN_FAKE_DIRECTORY").expect("fake agent directory"));
    thread::sleep(Duration::from_secs(1));
    std::fs::write(directory.join(name), "").expect("record the end");
}
fn request_id(line: &str) -> String {
    match line.find("\"id\":") {
        | Some(position) => {
            let value = line[position + 5..].trim_start();
            match value.starts_with('"') {
                | true => value[1..]
                    .find('"')
                    .map(|end| format!("\"{}\"", &value[1..end + 1]))
                    .unwrap_or_else(|| "null".to_string()),
                | false => value
                    .chars()
                    .take_while(|character| character.is_ascii_digit() || *character == '-')
                    .collect(),
            }
        }
        | None => "null".to_string(),
    }
}
fn send(writer: &mut BufWriter<io::StdoutLock<'_>>, message: &str) {
    writeln!(writer, "{message}").expect("write fake ACP response");
    writer.flush().expect("flush fake ACP response");
}
fn send_chunk(writer: &mut BufWriter<io::StdoutLock<'_>>, text: &str) {
    send_labeled(writer, text, "");
}
/// Send reply text with extra `label` fields, such as a message identifier.
fn send_labeled(writer: &mut BufWriter<io::StdoutLock<'_>>, text: &str, label: &str) {
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    send(
        writer,
        &format!(
            r#"{{"jsonrpc":"2.0","method":"session/update","params":{{"sessionId":"fake-session","update":{{"sessionUpdate":"agent_message_chunk","content":{{"type":"text","text":"{escaped}"}}{label}}}}}}}"#,
        ),
    );
}
/// Answer requests, with `label` fields on the text of a usual reply.
fn serve(label: &str) {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    let mut permission_prompt = None;
    let policy = std::env::var("ACORN_FAKE_POLICY").unwrap_or_default();
    let mut restricted = false;
    for line in stdin.lock().lines().map_while(Result::ok) {
        let id = request_id(&line);
        match () {
            | _ if line.contains("\"method\":\"initialize\"") => send(
                &mut writer,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"protocolVersion":1,"agentCapabilities":{{"promptCapabilities":{{"image":true}},"mcpCapabilities":{{"http":true}}}},"authMethods":[],"agentInfo":{{"name":"fake-acp","version":"1.0.0"}}}}}}"#,
                ),
            ),
            | _ if line.contains("\"method\":\"session/new\"") => {
                if std::env::var("CODEX_CONFIG").is_ok_and(|config| config.contains("\"shell_tool\": false")) {
                    assert!(line.contains("\"ephemeral\":true"));
                }
                if !policy.is_empty() {
                    assert!(line.contains("\"tools\":[]"));
                    assert!(line.contains("\"settingSources\":[]"));
                    assert!(line.contains("\"allowDangerouslySkipPermissions\":false"));
                }
                let modes = if policy == "missing" {
                    ""
                } else {
                    r#", "modes":{"currentModeId":"default","availableModes":[{"id":"plan","name":"Plan"}]}"#
                };
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"sessionId":"fake-session","configOptions":{CONFIG_OPTIONS}{modes}}}}}"#),
                );
            }
            | _ if line.contains("\"method\":\"session/set_mode\"") => {
                assert!(line.contains("\"modeId\":\"plan\""));
                match policy.as_str() {
                    | "reject" => send(
                        &mut writer,
                        &format!(r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32602,"message":"mode denied"}}}}"#),
                    ),
                    | "hang" => thread::sleep(Duration::from_secs(3)),
                    | _ => {
                        restricted = true;
                        send(&mut writer, &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{}}}}"#));
                    }
                }
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && !policy.is_empty() && !restricted => {
                std::fs::write("unexpected-prompt", "policy bypass").expect("record policy bypass");
                std::process::exit(8);
            }
            | _ if line.contains("\"method\":\"session/set_config_option\"") => send(
                &mut writer,
                &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"configOptions":{CONFIG_OPTIONS}}}}}"#),
            ),
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("\"text\":\"hang\"") => {
                thread::sleep(Duration::from_secs(3));
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"stopReason":"end_turn"}}}}"#),
                );
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("uses-a-tool") => {
                send(
                    &mut writer,
                    r#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"fake-session","update":{"sessionUpdate":"tool_call","toolCallId":"call-2","title":"read","status":"pending"}}}"#,
                );
                send(
                    &mut writer,
                    r#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"fake-session","update":{"sessionUpdate":"tool_call_update","toolCallId":"call-2","status":"completed"}}}"#,
                );
                send_chunk(&mut writer, "file contents");
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"stopReason":"end_turn"}}}}"#),
                );
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("outlives") => {
                let directory = std::path::PathBuf::from(std::env::var("ACORN_FAKE_DIRECTORY").expect("fake agent directory"));
                let program = std::env::current_exe().expect("fake agent path");
                std::process::Command::new(program).arg("outlive").spawn().expect("start a child process");
                std::fs::write(directory.join("started"), "").expect("record the start");
                outlive("agent-outlived");
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("shows-secret") => {
                send_chunk(&mut writer, &format!("[{}]", std::env::var("ACORN_FAKE_SECRET").unwrap_or_default()));
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"stopReason":"end_turn"}}}}"#),
                );
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("cut-off") => {
                send_chunk(&mut writer, "half an ans");
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"stopReason":"max_tokens"}}}}"#),
                );
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("early-exit") => {
                eprintln!("fake agent exited during prompt");
                std::process::exit(9);
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("\"text\":\"permission\"") => {
                permission_prompt = Some(id);
                send(
                    &mut writer,
                    r#"{"jsonrpc":"2.0","id":900,"method":"session/request_permission","params":{"sessionId":"fake-session","toolCall":{"toolCallId":"call-1"},"options":[{"optionId":"reject","name":"Reject","kind":"reject_once"}]}}"#,
                );
            }
            | _ if line.contains("\"method\":\"session/prompt\"")
                && line.contains("# Input Data (ZON)")
                && line.contains(r#"```zon\ntext:ZON-PASSTHROUGH\n```"#) =>
            {
                send_chunk(&mut writer, "zon prompt received");
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"stopReason":"end_turn"}}}}"#),
                );
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("check-0001") => {
                send_chunk(
                    &mut writer,
                    r#"{"fixes":[{"actions":[{"instructions":"Replace the title with a valid value","kind":"manual"}],"automation":"manual","confidence":0.9,"effects":{"elevation":false,"filesystem_write":false,"network":false,"package_manager":false,"process":false,"restart":false,"reversible":true},"finding_id":"check-0001","id":"fix-0001","rationale":"The title requires human review.","risk":"low","source_fingerprint":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","status":"proposed","summary":"Review the title","target":"activity.json"}],"version":"1"}"#,
                );
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"stopReason":"end_turn"}}}}"#),
                );
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("announced") => {
                send_chunk(&mut writer, "Info: Disabled tools {all}.");
                send_chunk(&mut writer, r#"```json {"answer":{"value":42}} ```"#);
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"stopReason":"end_turn"}}}}"#),
                );
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("only-notices") => {
                send_chunk(&mut writer, "Info: Disabled tools.");
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"stopReason":"end_turn"}}}}"#),
                );
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("labeled") => {
                send_chunk(&mut writer, "Info: Disabled tools.");
                send_labeled(&mut writer, "labeled ", LABEL);
                send_chunk(&mut writer, "Warning: Sign in again.");
                send_labeled(&mut writer, "answer", LABEL);
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"stopReason":"end_turn"}}}}"#),
                );
            }
            | _ if line.contains("\"method\":\"session/prompt\"") && line.contains("structured") => {
                send_chunk(&mut writer, r#"{"answer":42}"#);
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"stopReason":"end_turn"}}}}"#),
                );
            }
            | _ if line.contains("\"method\":\"session/prompt\"") => {
                send_labeled(&mut writer, "fake ", label);
                send_labeled(&mut writer, "response", label);
                send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"stopReason":"end_turn"}}}}"#),
                );
            }
            | _ if line.contains("\"id\":900") && line.contains("\"outcome\":\"selected\"") => match permission_prompt.take() {
                | Some(prompt_id) => send(
                    &mut writer,
                    &format!(r#"{{"jsonrpc":"2.0","id":{prompt_id},"result":{{"stopReason":"cancelled"}}}}"#),
                ),
                | None => {}
            },
            | _ => {}
        }
    }
}
