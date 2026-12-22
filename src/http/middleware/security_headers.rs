use laravel::http::{HeaderValue, Next, Request, Response, middleware};

/// Adds baseline non-duplicating security headers for web responses.
/// `X-Frame-Options` and `X-Content-Type-Options` are already managed by Laravel's built-in `SecurityHeaders`.
#[middleware]
pub async fn apply_security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();

    headers.insert(
        "referrer-policy",
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(self), microphone=(), geolocation=()"),
    );
    headers.insert(
        "content-security-policy-report-only",
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self' 'unsafe-inline' 'unsafe-eval' https://static.cloudflareinsights.com; style-src 'self' 'unsafe-inline' https://fonts.bunny.net; font-src 'self' https://fonts.bunny.net data:; img-src 'self' data: blob: https:; connect-src 'self' https://cloudflareinsights.com ws: wss:; frame-ancestors 'self'",
        ),
    );

    response
}
