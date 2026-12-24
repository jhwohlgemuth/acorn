//! Diagrams drawn in the Chromium session that PDF export uses.
use acorn_export::deck::{Drawing, Request};
use std::path::PathBuf;
#[cfg(feature = "pdf")]
use {
    acorn::io::export::pdf::{initialize_page, PdfSession},
    chromiumoxide::cdp::js_protocol::runtime::EvaluateParams,
    core::time::Duration,
    data_encoding::BASE64,
    serde::Deserialize,
    tokio::time::timeout,
};

/// Page that draws diagrams. Its policy blocks every request, so a diagram cannot reach the network or a local file.
#[cfg(feature = "pdf")]
const PAGE: &str = "<!doctype html><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; \
                    script-src 'wasm-unsafe-eval'; style-src 'unsafe-inline'; img-src data:; font-src data:\"><title>Diagrams</title>";
/// Longest a renderer may take to start, or a diagram to draw.
#[cfg(feature = "pdf")]
const PATIENCE: Duration = Duration::from_secs(60);
/// Starts the browser for the first diagram that needs drawing, and keeps it for the rest.
pub(super) struct Drawer {
    chrome_path: Option<PathBuf>,
    offline: bool,
    #[cfg(feature = "pdf")]
    session: Option<Result<PdfSession, String>>,
}
/// What `assets/diagram.js` returns.
#[cfg(feature = "pdf")]
#[derive(Deserialize)]
struct Outcome {
    error: Option<String>,
    svg: Option<String>,
}
impl Drawer {
    /// Nothing starts until a diagram needs drawing.
    pub(super) fn new(offline: bool, chrome_path: Option<PathBuf>) -> Self {
        Self {
            chrome_path,
            offline,
            #[cfg(feature = "pdf")]
            session: None,
        }
    }
}
#[cfg(feature = "pdf")]
impl Drawer {
    /// Stop the browser, if one started.
    pub(super) async fn close(self) {
        if let Some(Ok(session)) = self.session {
            session.close().await;
        }
    }
    /// Draw a diagram and check the result.
    pub(super) async fn draw(&mut self, request: &Request, target: &str) -> Result<Drawing, String> {
        if self.session.is_none() {
            self.session = Some(self.start().await);
        }
        let call = [request.language.to_string(), request.source.clone()].map(|text| serde_json::Value::String(text).to_string());
        let script = format!("window.acornDraw({})", call.join(", "));
        match &self.session {
            | Some(Ok(session)) => {
                let outcome = evaluate(session, script).await;
                outcome.and_then(|value| {
                    let outcome: Result<Outcome, String> = serde_json::from_value(value).map_err(|why| why.to_string());
                    outcome.and_then(|Outcome { error, svg }| match svg {
                        | Some(svg) => request.accept(&svg, target),
                        | None => Err(error.unwrap_or_else(|| "the renderer returned nothing".to_string())),
                    })
                })
            }
            | Some(Err(why)) => Err(why.clone()),
            | None => Err("no browser started".to_string()),
        }
    }
    async fn start(&self) -> Result<PdfSession, String> {
        let session = initialize_page(self.offline, self.chrome_path.as_deref()).await;
        match session {
            | Ok(session) => {
                let wasm = BASE64.encode(include_bytes!("../../../../assets/vendor/pikchr/pikchr.wasm"));
                let ready = format!(
                    "window.acornDraw = diagramRenderer({{ pikchr: Uint8Array.from(atob(\"{wasm}\"), (letter) => letter.charCodeAt(0)).buffer }}); true"
                );
                let scripts = [
                    include_str!("../../../../assets/vendor/mermaid/mermaid.min.js").to_string(),
                    include_str!("../../../../assets/vendor/pikchr/pikchr.js").to_string(),
                    include_str!("../../../../assets/diagram.js").to_string(),
                    ready,
                ];
                let mut result = session.page().set_content(PAGE).await.map(|_| ()).map_err(|why| why.to_string());
                for script in scripts {
                    if result.is_ok() {
                        // Each script ends in a value the browser can return.
                        result = evaluate(&session, format!("{script}\n;true")).await.map(|_| ());
                    }
                }
                match result {
                    | Ok(()) => Ok(session),
                    | Err(why) => {
                        session.close().await;
                        Err(format!("the diagram renderers did not start: {why}"))
                    }
                }
            }
            | Err(why) => Err(format!("no browser is available: {why}")),
        }
    }
}
#[cfg(not(feature = "pdf"))]
impl Drawer {
    /// Nothing to stop without a browser.
    pub(super) async fn close(self) {}
    /// Drawing needs the browser that PDF export uses.
    pub(super) async fn draw(&mut self, _request: &Request, _target: &str) -> Result<Drawing, String> {
        let _unused = (self.offline, &self.chrome_path);
        Err("this build has no PDF export browser".to_string())
    }
}
/// Run a script in the page and wait for its value.
#[cfg(feature = "pdf")]
async fn evaluate(session: &PdfSession, script: String) -> Result<serde_json::Value, String> {
    let parameters = EvaluateParams::builder()
        .expression(script)
        .await_promise(true)
        .return_by_value(true)
        .build();
    match parameters {
        | Ok(parameters) => match timeout(PATIENCE, session.page().evaluate_expression(parameters)).await {
            | Ok(Ok(result)) => result.value().cloned().ok_or_else(|| "the browser returned nothing".to_string()),
            | Ok(Err(why)) => Err(why.to_string()),
            | Err(_) => Err(format!("the browser took over {} seconds", PATIENCE.as_secs())),
        },
        | Err(why) => Err(why),
    }
}
