use axum::Json;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginationLinks {
    #[serde(rename = "self")]
    pub self_link: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub page: u32,
    #[serde(rename = "pageSize")]
    pub page_size: u32,
    #[serde(rename = "totalItems")]
    pub total_items: i64,
    #[serde(rename = "totalPages")]
    pub total_pages: u32,
    #[serde(rename = "_links")]
    pub links: PaginationLinks,
}

impl<T> PaginatedResponse<T> {
    /// Construct a paginated response with computed `totalPages` and `_links`.
    pub fn new(
        base_path: &str,
        items: Vec<T>,
        page: u32,
        page_size: u32,
        raw_total_items: i64,
        extra_params: &[(&str, String)],
    ) -> Self {
        let (total_items, total_pages) = compute_total_pages(raw_total_items, page_size);
        let links = build_pagination_links(base_path, page, page_size, total_pages, extra_params);
        Self {
            items,
            page,
            page_size,
            total_items,
            total_pages,
            links,
        }
    }
}

/// Normalize 1-based `page` (default 1) and `per_page` (default 20, max 100) into `(page, per_page, offset)`.
pub fn normalize_pagination(page: Option<u32>, per_page: Option<u32>) -> (u32, u32, i64) {
    let page = page.unwrap_or(1).max(1);
    let per_page = per_page.unwrap_or(20).clamp(1, 100);
    let offset = i64::from(page - 1) * i64::from(per_page);
    (page, per_page, offset)
}

/// Compute `(total_items, total_pages)` from a raw count and page size.
pub fn compute_total_pages(total_items: i64, page_size: u32) -> (i64, u32) {
    let total_items = total_items.max(0);
    let total_pages = if total_items == 0 {
        0
    } else {
        (total_items as u64).div_ceil(u64::from(page_size)) as u32
    };
    (total_items, total_pages)
}

/// Percent-encode a query parameter value using RFC 3986 unreserved characters.
fn encode_query_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// Build a single paginated URL with query parameters.
fn build_page_url(
    base_url: &str,
    page: u32,
    page_size: u32,
    extra_params: &[(&str, String)],
) -> String {
    let mut url = format!("{base_url}?page={page}&per_page={page_size}");
    for (k, v) in extra_params {
        url.push('&');
        url.push_str(k);
        url.push('=');
        url.push_str(&encode_query_component(v));
    }
    url
}

/// Build `_links` (`self`, `next`, `prev`) for a paginated endpoint.
pub fn build_pagination_links(
    base_path: &str,
    page: u32,
    page_size: u32,
    total_pages: u32,
    extra_params: &[(&str, String)],
) -> PaginationLinks {
    PaginationLinks {
        self_link: build_page_url(base_path, page, page_size, extra_params),
        next: if page < total_pages {
            Some(build_page_url(base_path, page + 1, page_size, extra_params))
        } else {
            None
        },
        prev: if page > 1 {
            Some(build_page_url(base_path, page - 1, page_size, extra_params))
        } else {
            None
        },
    }
}

/// Build an RFC 8288 / GitLab-style `Link` header (`prev`, `next`, `first`, `last`).
pub fn build_link_header(
    base_url: &str,
    page: u32,
    page_size: u32,
    total_pages: u32,
    extra_params: &[(&str, String)],
) -> Option<String> {
    if total_pages == 0 {
        return None;
    }
    let mut parts = Vec::new();
    if page > 1 {
        parts.push(format!(
            "<{}>; rel=\"prev\"",
            build_page_url(base_url, page - 1, page_size, extra_params)
        ));
    }
    if page < total_pages {
        parts.push(format!(
            "<{}>; rel=\"next\"",
            build_page_url(base_url, page + 1, page_size, extra_params)
        ));
    }
    parts.push(format!(
        "<{}>; rel=\"first\"",
        build_page_url(base_url, 1, page_size, extra_params)
    ));
    parts.push(format!(
        "<{}>; rel=\"last\"",
        build_page_url(base_url, total_pages, page_size, extra_params)
    ));
    Some(parts.join(", "))
}

/// Build a `200 OK` JSON response with GitLab/RFC 8288 pagination headers (`link`, `cache-control`, `x-*`).
pub fn paginated_json_response<T: Serialize>(
    req_headers: &HeaderMap,
    base_path: &str,
    extra_params: &[(&str, String)],
    body: &PaginatedResponse<T>,
) -> Response {
    let base_url = match req_headers.get(header::HOST).and_then(|v| v.to_str().ok()) {
        Some(host) => {
            let proto = req_headers
                .get("x-forwarded-proto")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("http");
            format!("{proto}://{host}{base_path}")
        }
        None => base_path.to_string(),
    };

    let mut response = (StatusCode::OK, Json(body)).into_response();
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));

    if let Some(link_value) = build_link_header(
        &base_url,
        body.page,
        body.page_size,
        body.total_pages,
        extra_params,
    ) && let Ok(val) = HeaderValue::from_str(&link_value)
    {
        headers.insert(header::LINK, val);
    }
    if let Ok(val) = HeaderValue::from_str(&body.page.to_string()) {
        headers.insert("x-page", val);
    }
    if let Ok(val) = HeaderValue::from_str(&body.page_size.to_string()) {
        headers.insert("x-per-page", val);
    }
    if let Ok(val) = HeaderValue::from_str(&body.total_items.to_string()) {
        headers.insert("x-total", val);
    }
    if let Ok(val) = HeaderValue::from_str(&body.total_pages.to_string()) {
        headers.insert("x-total-pages", val);
    }
    if body.page < body.total_pages
        && let Ok(val) = HeaderValue::from_str(&(body.page + 1).to_string())
    {
        headers.insert("x-next-page", val);
    }
    if body.page > 1
        && let Ok(val) = HeaderValue::from_str(&(body.page - 1).to_string())
    {
        headers.insert("x-prev-page", val);
    }

    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_pagination_clamps_bounds_and_computes_offset() {
        assert_eq!(normalize_pagination(None, None), (1, 20, 0));
        assert_eq!(normalize_pagination(Some(0), Some(0)), (1, 1, 0));
        assert_eq!(normalize_pagination(Some(3), Some(500)), (3, 100, 200));
    }

    #[test]
    fn build_pagination_links_and_totals_match_expected_shape() {
        assert_eq!(compute_total_pages(0, 20), (0, 0));
        assert_eq!(compute_total_pages(1500, 50), (1500, 30));

        let mid = build_pagination_links(
            "/api/v1/auth/users",
            2,
            50,
            30,
            &[("search", "adi putra".to_string())],
        );
        assert_eq!(
            mid.self_link,
            "/api/v1/auth/users?page=2&per_page=50&search=adi%20putra"
        );
        assert_eq!(
            mid.next.as_deref(),
            Some("/api/v1/auth/users?page=3&per_page=50&search=adi%20putra")
        );
        assert_eq!(
            mid.prev.as_deref(),
            Some("/api/v1/auth/users?page=1&per_page=50&search=adi%20putra")
        );

        let first = build_pagination_links("/api/v1/auth/users", 1, 20, 1, &[]);
        assert!(first.prev.is_none());
        assert!(first.next.is_none());

        let link_hdr = build_link_header("https://api.example.com/api/v1/auth/users", 2, 3, 3, &[])
            .expect("link header");
        assert_eq!(
            link_hdr,
            "<https://api.example.com/api/v1/auth/users?page=1&per_page=3>; rel=\"prev\", <https://api.example.com/api/v1/auth/users?page=3&per_page=3>; rel=\"next\", <https://api.example.com/api/v1/auth/users?page=1&per_page=3>; rel=\"first\", <https://api.example.com/api/v1/auth/users?page=3&per_page=3>; rel=\"last\""
        );
        assert!(build_link_header("/api/v1/auth/users", 1, 20, 0, &[]).is_none());
    }
}
