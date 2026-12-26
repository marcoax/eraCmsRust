//! The port the server listens on, and the `APP_URL` that goes with it.

use std::io;
use std::net::TcpListener;

use laravel::config::Env;

/// `SERVER_PORT`, or the framework's own default when it gives no usable port.
pub(super) fn current(env: &Env) -> u16 {
    env.get::<u16>("SERVER_PORT").filter(|port| *port > 0).unwrap_or(8000)
}

pub(super) fn parse(answer: &str) -> Option<u16> {
    answer.trim().parse().ok().filter(|port| *port > 0)
}

pub(super) fn is_in_use(env: &Env, port: u16) -> bool {
    let host = env
        .get::<String>("SERVER_HOST")
        .unwrap_or_else(|| "127.0.0.1".to_owned());
    TcpListener::bind((host.as_str(), port)).is_err_and(|error| error.kind() == io::ErrorKind::AddrInUse)
}

/// `app_url` on `port`, when it is an address of this machine that leads elsewhere. Any other host is the operator's.
pub(super) fn local_url_on(app_url: &str, port: u16) -> Option<String> {
    let (scheme, rest) = app_url.split_once("://")?;
    let (authority, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    let (host, current) = authority
        .split_once(':')
        .map_or((authority, None), |(host, current)| (host, Some(current)));
    if !host.eq_ignore_ascii_case("localhost") && host != "127.0.0.1" {
        return None;
    }
    let implied = if scheme.eq_ignore_ascii_case("https") { 443 } else { 80 };
    let current = current.map_or(Some(implied), parse);
    (current != Some(port)).then(|| format!("{scheme}://{host}:{port}{path}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_address_of_this_machine_takes_the_port() {
        let cases = [
            ("http://localhost:8000", Some("http://localhost:8010")),
            ("http://127.0.0.1", Some("http://127.0.0.1:8010")),
            ("https://LocalHost:8000/site/", Some("https://LocalHost:8010/site/")),
            ("http://localhost:8010", None),
            ("https://example.org", None),
            ("http://localhost.example.org:8000", None),
            ("http://localhost@example.org:8000", None),
        ];
        for (app_url, expected) in cases {
            assert_eq!(local_url_on(app_url, 8010).as_deref(), expected, "{app_url}");
        }
    }
}
