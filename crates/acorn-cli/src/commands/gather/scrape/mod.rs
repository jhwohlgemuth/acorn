//! Page extraction for `gather --scrape`
use crate::{
    cli::arguments::{FieldInferenceKind, InferenceArgs, InferenceBackendKind, ScrapeArgs},
    commands::infer::ConfiguredInference,
};
use acorn::io::{
    api::openai::Generation,
    document::SourceDocument,
    gather::{
        backend::BackendTransport,
        extraction::{Field, Requirement, SelectorRequest},
        fetch::FetchPolicy,
        inference::{
            InferenceCapability, InferenceLimits, InferenceParameters, ProviderAdapter, ProviderIdentity, MAX_INFERENCE_CONTENT_BYTES,
            MAX_INFERENCE_RESPONSE_BYTES,
        },
        pipeline::{Assistant, Extraction, Page, Pipeline},
    },
    ApiResult,
};
use color_eyre::eyre::eyre;
use core::{future::pending, iter::once};
use futures::{stream, FutureExt, StreamExt};
use jiff::SignedDuration;
use tokio::signal::ctrl_c;

/// Output tokens allowed for one answer; reasoning models spend part of this before they write.
const MAX_OUTPUT_TOKENS: u32 = 8192;
/// Longest time one request may take under the gather inference contract.
const MAX_TIMEOUT: SignedDuration = SignedDuration::from_mins(10);

type FieldAssistant = Assistant<BackendTransport<ConfiguredInference>>;
type Loaded = (Vec<ApiResult<SourceDocument>>, Vec<Extraction>);
/// Compiled selectors and, when requested, a provider for required fields they leave empty.
#[derive(Debug)]
pub(crate) struct Scrape {
    assistant: Option<FieldAssistant>,
    pipeline: Pipeline,
}
impl Scrape {
    /// Check every scrape argument before any request is made; returns `None` without `--scrape`.
    pub(crate) fn from_args(arguments: &ScrapeArgs, offline: bool) -> ApiResult<Option<Self>> {
        if arguments.scrape {
            arguments
                .requests()
                .and_then(|requests| Pipeline::new(requests, FetchPolicy::default()))
                .and_then(|pipeline| arguments.assistant(offline).map(|assistant| Some(Self { assistant, pipeline })))
        } else {
            Ok(None)
        }
    }
    /// Fetch and extract every page in input order.
    ///
    /// Each page yields its document. A rejected page or an unresolved required
    /// field adds an error beside it.
    pub(super) async fn load(&self, sources: &[String], offline: bool) -> ApiResult<Loaded> {
        match self.pipeline.run(sources, offline).await {
            | Ok(pages) => {
                let cancel = interrupted().shared();
                let resolve = |page: Page| {
                    let cancel = cancel.clone();
                    async move {
                        match &self.assistant {
                            | Some(assistant) => assistant.resolve(page, cancel).await,
                            | None => page,
                        }
                    }
                };
                let pages = stream::iter(pages).then(resolve).collect::<Vec<_>>().await;
                let (values, extractions): (Vec<_>, Vec<_>) = pages
                    .into_iter()
                    .map(|page| {
                        let (document, extraction) = page.into_parts();
                        let source = SourceDocument::from_bytes(document.body().as_bytes(), document.final_uri());
                        match extraction {
                            | Ok(extraction) => {
                                let missing = unresolved(&extraction).into_iter().map(Err);
                                (once(source).chain(missing).collect::<Vec<_>>(), Some(extraction))
                            }
                            | Err(why) => (vec![source, Err(why)], None),
                        }
                    })
                    .unzip();
                Ok((values.into_iter().flatten().collect(), extractions.into_iter().flatten().collect()))
            }
            | Err(why) => Err(why),
        }
    }
}
impl ScrapeArgs {
    fn assistant(&self, offline: bool) -> ApiResult<Option<FieldAssistant>> {
        self.inference
            .map(|kind| {
                let (backend, provider, temperature_milli) = match kind {
                    | FieldInferenceKind::Ollama => (InferenceBackendKind::Ollama, "ollama", 0),
                    // Models with fixed sampling reject any other temperature.
                    | FieldInferenceKind::Openai => (InferenceBackendKind::Openai, "openai", 1000),
                };
                let arguments = InferenceArgs {
                    backend,
                    base_url: self.base_url.clone(),
                    endpoint_mode: self.endpoint_mode,
                    model: self.model.clone(),
                    timeout: self.timeout,
                    ..InferenceArgs::default()
                };
                let parameters = InferenceParameters {
                    max_output_tokens: MAX_OUTPUT_TOKENS,
                    seed: None,
                    temperature_milli,
                };
                let limits = InferenceLimits {
                    max_response_bytes: MAX_INFERENCE_RESPONSE_BYTES,
                    timeout_millis: u64::try_from(self.timeout.as_millis()).unwrap_or(u64::MAX),
                };
                let identity = ProviderIdentity {
                    model: self.model.clone().unwrap_or_default(),
                    provider: provider.to_owned(),
                    revision: None,
                };
                let capability = InferenceCapability {
                    fields: Field::ALL.into_iter().collect(),
                    max_content_bytes: MAX_INFERENCE_CONTENT_BYTES,
                };
                (self.timeout <= MAX_TIMEOUT)
                    .then_some(())
                    .ok_or_else(|| eyre!("--timeout must be at most 10 minutes"))
                    .and_then(|()| ConfiguredInference::from_args(&arguments, offline))
                    .map(|configured| {
                        let transport = BackendTransport::new(configured.with_generation(Generation::from(&parameters)));
                        Assistant::new(ProviderAdapter::new(identity, capability, transport), parameters, limits)
                    })
            })
            .transpose()
    }
    /// Combine selectors with their attributes and requirements.
    fn requests(&self) -> ApiResult<Vec<SelectorRequest>> {
        let attributes = self.attribute.iter().map(|mapping| {
            mapping
                .split_once('=')
                .ok_or_else(|| eyre!("Expected a FIELD=NAME attribute mapping"))
                .and_then(|(field, name)| field.trim().parse::<Field>().map(|field| (field, name.trim())))
        });
        SelectorRequest::parse_all(&self.selector)
            .and_then(|requests| attributes.collect::<ApiResult<Vec<_>>>().map(|attributes| (requests, attributes)))
            .and_then(|(requests, attributes)| {
                let named = attributes.iter().map(|(field, _)| field).chain(&self.require);
                let unmapped = named.copied().find(|field| !requests.iter().any(|request| request.field() == *field));
                let repeated = attributes.iter().enumerate().any(|(index, (field, _))| {
                    let earlier = attributes.iter().take(index);
                    earlier.map(|(other, _)| other).any(|other| other == field)
                });
                let configured = requests.into_iter().map(|request| {
                    let field = request.field();
                    let request = if self.require.contains(&field) {
                        request.with_requirement(Requirement::Required)
                    } else {
                        request
                    };
                    match attributes.iter().find(|(other, _)| *other == field) {
                        | Some((_, name)) => request.with_attribute(name),
                        | None => Ok(request),
                    }
                });
                match unmapped {
                    | Some(field) => Err(eyre!("{} needs a --selector mapping", field.path())),
                    | None if repeated => Err(eyre!("Each field accepts one --attribute")),
                    | None => configured.collect(),
                }
            })
    }
}
/// Complete on Ctrl+C; never complete when the signal cannot be observed.
async fn interrupted() {
    if ctrl_c().await.is_err() {
        pending::<()>().await;
    }
}
fn unresolved(extraction: &Extraction) -> Vec<color_eyre::Report> {
    let outcome = extraction.inference().map(|outcome| match (&outcome.error, outcome.rejected.first()) {
        | (Some(why), _) => format!("; {why}"),
        | (None, Some(rejection)) => format!("; the proposed value was rejected: {}", rejection.reason),
        | (None, None) => "; the model proposed no value".to_owned(),
    });
    let detail = outcome.unwrap_or_default();
    let uri = &extraction.source().final_uri;
    let missing = extraction.unresolved().into_iter();
    missing
        .map(|field| eyre!("{uri} — required field {} was not found{detail}", field.path()))
        .collect()
}

#[cfg(test)]
mod tests;
