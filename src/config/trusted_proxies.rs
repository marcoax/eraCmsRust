use laravel::config::Section;
use laravel::http::MiddlewareConfig;

/// The reverse proxies whose `X-Forwarded-*` headers give the client's address, scheme and host.
#[derive(Clone, Section)]
pub(crate) struct TrustedProxies {
    #[env("ERACMS_TRUSTED_PROXIES", separator = ",", default = Vec::new())]
    pub networks: Vec<String>,
}

impl TrustedProxies {
    /// Leaves the framework's default when none is listed, which on Laravel Cloud trusts its load balancer.
    pub fn apply(&self, middleware: &mut MiddlewareConfig) {
        if self.networks.is_empty() {
            return;
        }
        if let Err(error) = middleware.try_trust_proxies(&self.networks) {
            panic!("ERACMS_TRUSTED_PROXIES is invalid: {error}");
        }
    }
}
