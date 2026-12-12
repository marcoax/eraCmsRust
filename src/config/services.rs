use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// The Google Maps Platform project the admin map picker uses, as eraCms PHP's `GMAPS_KEY` setting.
#[derive(Debug, Clone, Section)]
pub struct GoogleMaps {
    /// A browser key for the Maps JavaScript API and the Geocoding API; without it the map shows as unavailable.
    #[env("GOOGLE_MAPS_BROWSER_KEY")]
    pub browser_key: Option<String>,
}
