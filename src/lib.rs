//! Return the client address supplied by Cloudflare, without parsing or rewriting it.

use http::{HeaderMap, Response, header::CONTENT_TYPE};

/// Construct the response for a request handled by the Worker.
///
/// The absent header produces an empty body with status 200. A present
/// header is returned verbatim, including an IPv6 address or empty value.
#[must_use = "Return the constructed response to the client"]
pub fn client_ip_response(headers: &HeaderMap) -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    if let Some(ip) = headers.get("cf-connecting-ip") {
        response.body_mut().extend_from_slice(ip.as_bytes());
        response.headers_mut().insert(
            CONTENT_TYPE,
            http::HeaderValue::from_static("text/plain;charset=UTF-8"),
        );
    }
    response
}

#[cfg(target_arch = "wasm32")]
#[worker::event(fetch)]
async fn fetch(
    request: worker::HttpRequest,
    _env: worker::Env,
    _context: worker::Context,
) -> worker::Result<Response<http_body_util::Full<bytes::Bytes>>> {
    Ok(client_ip_response(request.headers()).map(|body| http_body_util::Full::new(body.into())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::{HeaderValue, StatusCode};

    #[test]
    fn returns_the_exact_client_header_value() {
        for ip in ["203.0.113.7", "2001:db8::7", ""] {
            let mut headers = HeaderMap::new();
            headers.insert("CF-Connecting-IP", HeaderValue::from_static(ip));
            let response = client_ip_response(&headers);
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.body(), ip.as_bytes());
            assert_eq!(response.headers()[CONTENT_TYPE], "text/plain;charset=UTF-8");
        }
    }

    #[test]
    fn absent_header_is_empty_and_successful() {
        let response = client_ip_response(&HeaderMap::new());
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.body(), b"");
        assert!(!response.headers().contains_key(CONTENT_TYPE));
    }
}
