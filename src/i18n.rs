use axum::http::HeaderMap;

tokio::task_local! {
    static REQUEST_LOCALE: String;
    static REQUEST_TRACE_ID: String;
}

/// Resolve locale from Accept-Language header. Supports `en` and `id` (default: `en`).
pub fn resolve_locale(headers: &HeaderMap) -> String {
    let raw = headers
        .get(axum::http::header::ACCEPT_LANGUAGE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("en")
        .to_lowercase();

    // Simple negotiation: prefer Indonesian if explicitly requested.
    for part in raw.split(',') {
        let tag = part.split(';').next().unwrap_or("").trim();
        if tag.starts_with("id") {
            return "id".to_string();
        }
        if tag.starts_with("en") {
            return "en".to_string();
        }
    }
    "en".to_string()
}

pub fn current_locale() -> String {
    REQUEST_LOCALE
        .try_with(|l| l.clone())
        .unwrap_or_else(|_| "en".to_string())
}

pub fn current_trace_id() -> Option<String> {
    REQUEST_TRACE_ID.try_with(|id| id.clone()).ok()
}

/// Run a future with request locale bound for `t!` lookups.
#[allow(dead_code)]
pub async fn scope_locale<F>(locale: String, fut: F) -> F::Output
where
    F: std::future::Future,
{
    REQUEST_LOCALE.scope(locale, fut).await
}

/// Run a future with request locale + trace id bound.
pub async fn scope_request_context<F>(locale: String, trace_id: String, fut: F) -> F::Output
where
    F: std::future::Future,
{
    REQUEST_LOCALE
        .scope(locale, REQUEST_TRACE_ID.scope(trace_id, fut))
        .await
}

/// Translate a key using the current request locale.
pub fn t(key: &str) -> String {
    let locale = current_locale();
    rust_i18n::t!(key, locale = locale.as_str()).to_string()
}

/// Translate a key with args using the current request locale.
#[macro_export]
macro_rules! tr {
    ($key:expr) => {
        $crate::i18n::t($key)
    };
    ($key:expr, $($name:ident = $value:expr),+ $(,)?) => {{
        let locale = $crate::i18n::current_locale();
        rust_i18n::t!($key, locale = locale.as_str(), $($name = $value),+).to_string()
    }};
}
