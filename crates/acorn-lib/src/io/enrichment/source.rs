use super::agent::AssistedReport;
use super::{
    stream, ApiResult, Enrich, EnrichmentResult, InputOutput, Location, ResearchActivity, SourceDocument, SourceDocuments, StreamExt, String,
    ToString, Vec,
};

/// One document after enrichment.
#[derive(Clone, Debug)]
pub struct EnrichedSource {
    /// Values that a lookup contradicts. The document keeps its own.
    pub conflicts: Vec<String>,
    /// The enriched document, or the original when it is no research activity or cannot be enriched.
    pub document: SourceDocument,
    /// Lookups that failed.
    pub failures: Vec<String>,
    /// Whether enrichment changed the research activity.
    pub is_changed: bool,
    /// The enriched research activity as JSON.
    pub json: Option<String>,
    /// What each step of a planned enrichment found.
    pub report: Option<Box<AssistedReport>>,
}
impl EnrichedSource {
    fn unchanged(document: SourceDocument, failures: Vec<String>) -> Self {
        Self {
            conflicts: Vec::new(),
            document,
            failures,
            is_changed: false,
            json: None,
            report: None,
        }
    }
}
impl SourceDocument {
    /// Enrich a research activity with the given capabilities. Any other document stays as it is.
    pub async fn enrich_with<E>(&self, capabilities: &E) -> EnrichedSource
    where
        E: Enrich<(Location, ResearchActivity), Output = ApiResult<EnrichmentResult<ResearchActivity>>>,
    {
        match ResearchActivity::parse(&self.content) {
            | Some(data) => {
                let before = serde_json::to_string(&data);
                let enriched = capabilities.enrich((Location::from(self.source.as_str()), data)).await;
                let encoded = enriched.and_then(|result| {
                    let after = serde_json::to_string(&result.data);
                    after.map(|json| (result, json)).map_err(Into::into)
                });
                match encoded {
                    | Ok((result, json)) => {
                        let document = Self::init().content(json.clone()).format(self.format.clone());
                        EnrichedSource {
                            conflicts: result.conflicts,
                            document: document.source(self.source.clone()).build(),
                            failures: result.failures,
                            is_changed: before.is_ok_and(|before| before != json),
                            json: Some(json),
                            report: result.report,
                        }
                    }
                    | Err(why) => EnrichedSource::unchanged(self.clone(), vec![why.to_string()]),
                }
            }
            | None => EnrichedSource::unchanged(self.clone(), Vec::new()),
        }
    }
}
impl SourceDocuments {
    /// Enrich each document in order, or return them unchanged without capabilities.
    pub async fn enrich_with<E>(&self, capabilities: Option<&E>) -> Vec<EnrichedSource>
    where
        E: Enrich<(Location, ResearchActivity), Output = ApiResult<EnrichmentResult<ResearchActivity>>>,
    {
        match capabilities {
            | None => {
                let documents = self.0.iter().cloned();
                documents.map(|document| EnrichedSource::unchanged(document, Vec::new())).collect()
            }
            | Some(capabilities) => {
                stream::iter(self.0.iter())
                    .then(|document| document.enrich_with(capabilities))
                    .collect()
                    .await
            }
        }
    }
}
