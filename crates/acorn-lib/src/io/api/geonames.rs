//! Module for downloading, parsing, and using GeoNames data
//!
//! See [Geonames web services documentation](https://www.geonames.org/export/web-services.html) for more information
use crate::io::api::{ApiResult, Endpoint, NoFallback, TextResponse};
use crate::io::http::ReqwestHttpService;
use acorn_schema::geonames::Countries;

/// Type alias for GeoNames API reponse for country data, which is returned as TSV text that can be parsed into structured data
pub type SearchResponse = TextResponse;
/// Pull GeoNames country data from the API and parse it into structured data
pub async fn download() -> ApiResult<Countries> {
    match Endpoint::from_template("geonames") {
        | Ok(endpoint) => {
            let service = ReqwestHttpService::default();
            let response = endpoint.fetch::<SearchResponse, NoFallback>(&service, "countries", Vec::new()).await;
            response.map(|text| text.to_string().into())
        }
        | Err(why) => Err(why),
    }
}
