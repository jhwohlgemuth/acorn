//! Operation-local network authority for reviewed read-only source capture.
use super::{ApiResult, HttpMethod, HttpRequest};
use color_eyre::eyre::eyre;
use core::future::Future;

tokio::task_local! {
    static SOURCE: (String, usize);
}
/// Run a capture with exact-origin GET authority, bounded bodies and no redirects or anonymous retry.
///
/// The scope applies to awaited [`super::ReqwestHttpService`] requests in this task. Captures
/// must not spawn detached request tasks. Other operations retain their existing transport policy.
pub async fn capture<T>(origin: &str, maximum: usize, operation: impl Future<Output = ApiResult<T>>) -> ApiResult<T> {
    let valid = reqwest::Url::parse(origin).is_ok_and(|url| url.scheme() == "https" && url.origin().ascii_serialization() == origin);
    if !valid || maximum == 0 || maximum > 4 * 1024 * 1024 {
        Err(eyre!("Invalid reviewed source authority or response limit"))
    } else {
        SOURCE.scope((origin.to_string(), maximum), operation).await
    }
}
pub(super) fn constrain(mut request: HttpRequest) -> ApiResult<HttpRequest> {
    match SOURCE.try_with(Clone::clone) {
        | Ok((origin, maximum)) => {
            let valid = reqwest::Url::parse(&request.url).is_ok_and(|url| {
                url.origin().ascii_serialization() == origin && url.username().is_empty() && url.password().is_none() && url.fragment().is_none()
            });
            if !valid || !matches!(request.method, HttpMethod::Get) {
                Err(eyre!("Reviewed capture refuses requests outside its read-only source authority"))
            } else {
                request.allow_anonymous_fallback = false;
                request.follow_redirects = false;
                request.max_response_bytes = Some(request.max_response_bytes.map_or(maximum, |limit| limit.min(maximum)));
                request.sensitive_url = true;
                Ok(request)
            }
        }
        | Err(_) => Ok(request),
    }
}

#[cfg(test)]
mod tests;
