use laravel::config::Section;
use laravel::http::MiddlewareConfig;

/// The reverse proxies whose `X-Forwarded-*` headers give the client's address, scheme and host.
#[derive(Clone, Section)]
pub(crate) struct TrustedProxies {
    #[env("ERACMS_TRUSTED_PROXIES", separator = ",", default = Vec::new())]
    pub networks: Vec<String>,
    #[env("ERACMS_TRUSTED_FORWARDED_HEADERS", separator = ",", default = Vec::new())]
    pub forwarded_headers: Vec<String>,
}

/// The headers `trust_forwarded_headers` accepts: it panics on any other without naming the variable.
const FORWARDED_HEADERS: [&str; 6] = [
    "Forwarded",
    "X-Forwarded-For",
    "X-Forwarded-Host",
    "X-Forwarded-Port",
    "X-Forwarded-Prefix",
    "X-Forwarded-Proto",
];

impl TrustedProxies {
    /// Each list left empty keeps the framework's default: no headers are refused, and only Laravel Cloud's load
    /// balancer is trusted, there.
    pub fn apply(&self, middleware: &mut MiddlewareConfig) {
        self.apply_forwarded_headers(middleware);
        if self.networks.is_empty() {
            return;
        }
        if let Err(error) = middleware.try_trust_proxies(&self.networks) {
            panic!("ERACMS_TRUSTED_PROXIES is invalid: {error}");
        }
    }

    fn apply_forwarded_headers(&self, middleware: &mut MiddlewareConfig) {
        if self.forwarded_headers.is_empty() {
            return;
        }
        for header in &self.forwarded_headers {
            assert!(
                FORWARDED_HEADERS
                    .iter()
                    .any(|known| known.eq_ignore_ascii_case(header.trim())),
                "ERACMS_TRUSTED_FORWARDED_HEADERS is invalid: `{header}` is not one of {}",
                FORWARDED_HEADERS.join(", "),
            );
        }
        middleware.trust_forwarded_headers(&self.forwarded_headers);
    }
}
