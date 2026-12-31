//! Which key a request carries (contract section 2.0.1).

use mcpd_core::generated::{KeyScope, KEY_ROUTES};

use crate::Config;

/// The key for each scope that has its own, and the API key for the rest.
#[derive(Clone, Default)]
pub(crate) struct Keys {
    api_key: Option<String>,
    scoped: Vec<(KeyScope, String)>,
}

impl std::fmt::Debug for Keys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let scopes: Vec<_> = self.scoped.iter().map(|(scope, _)| scope).collect();
        f.debug_struct("Keys").field("scoped", &scopes).finish_non_exhaustive()
    }
}

impl Keys {
    /// Choose the key for each scope.
    ///
    /// A key given in code beats the environment, but one equal to its own
    /// variable came from there: `with_api_key(env::var("MCPD_API_KEY")?)` must
    /// not hide `MCPD_READ_KEY`, which `mcpd signup` writes beside it.
    pub(crate) fn new(config: &Config, get: impl Fn(&str) -> Option<String>) -> Self {
        // A secret that a CI system does not have arrives as an empty variable.
        let set = |key: &Option<String>| key.clone().filter(|key| !key.is_empty());
        let in_code = |key: &Option<String>, variable: &str| {
            set(key).filter(|key| get(variable).as_ref() != Some(key))
        };
        let api_key = in_code(&config.api_key, "MCPD_API_KEY");
        let scoped = [
            (KeyScope::Read, &config.read_key, "MCPD_READ_KEY"),
            (KeyScope::Write, &config.write_key, "MCPD_WRITE_KEY"),
            (KeyScope::Execute, &config.execute_key, "MCPD_EXECUTE_KEY"),
            (KeyScope::Worker, &config.worker_key, "MCPD_WORKER_KEY"),
        ]
        .into_iter()
        .filter_map(|(scope, key, variable)| {
            in_code(key, variable)
                .or_else(|| api_key.clone())
                .or_else(|| set(key))
                .map(|key| (scope, key))
        })
        .collect();
        Self { api_key: set(&config.api_key), scoped }
    }

    /// The key for one request.
    pub(crate) fn for_request(&self, method: &str, path: &str) -> Option<&str> {
        let scope = scope_of(method, path);
        self.scoped
            .iter()
            .find(|(s, _)| Some(*s) == scope)
            .map(|(_, key)| key)
            .or(self.api_key.as_ref())
            .map(String::as_str)
    }
}

/// The scope a request needs, or `None` for one outside the generated table.
fn scope_of(method: &str, path: &str) -> Option<KeyScope> {
    if method == "GET" {
        return Some(KeyScope::Read);
    }
    KEY_ROUTES
        .iter()
        .find(|(m, template, _)| *m == method && matches(template, path))
        .map(|(_, _, scope)| *scope)
}

fn matches(template: &str, path: &str) -> bool {
    let (mut want, mut parts) = (template.split('/'), path.split('/'));
    loop {
        match (want.next(), parts.next()) {
            (None, None) => return true,
            (Some(w), Some(p)) if w == p || w.starts_with('{') => {}
            _ => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(config: Config, env: &[(&str, &str)]) -> Keys {
        let env: Vec<_> = env.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
        Keys::new(&config, |name| env.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()))
    }

    const SIGNUP: &[(&str, &str)] = &[
        ("MCPD_API_KEY", "ingest"),
        ("MCPD_READ_KEY", "read"),
        ("MCPD_WRITE_KEY", "write"),
        ("MCPD_EXECUTE_KEY", "execute"),
        ("MCPD_WORKER_KEY", "worker"),
    ];

    fn from_signup() -> Config {
        Config::from_source(|name| {
            SIGNUP.iter().find(|(k, _)| *k == name).map(|(_, v)| (*v).to_owned())
        })
    }

    #[test]
    fn each_request_carries_the_key_of_its_scope() {
        let k = keys(from_signup(), SIGNUP);
        for (method, path, want) in [
            ("POST", "/v1/ingest", "ingest"),
            ("GET", "/v1/api/traces", "read"),
            ("POST", "/v1/api/spans/query", "read"),
            ("POST", "/v1/api/experiments", "write"),
            ("POST", "/v1/api/experiments/exp-1/score", "write"),
            ("PUT", "/v1/api/prompts/a%2Fb/labels/production", "write"),
            ("POST", "/v1/api/runs/run-1/cancel", "execute"),
            ("DELETE", "/v1/api/schedules/nightly", "execute"),
            ("POST", "/v1/api/steps/lease-1/complete", "worker"),
            ("DELETE", "/v1/api/traces/abc", "ingest"),
        ] {
            assert_eq!(k.for_request(method, path), Some(want), "{method} {path}");
        }
    }

    #[test]
    fn one_key_serves_every_scope_that_has_none() {
        let k = keys(Config::default().with_api_key("only"), &[]);
        assert_eq!(k.for_request("GET", "/v1/api/traces"), Some("only"));
        assert_eq!(k.for_request("POST", "/v1/ingest"), Some("only"));
        assert_eq!(keys(Config::default(), &[]).for_request("GET", "/v1/api/traces"), None);
    }

    #[test]
    fn a_key_in_code_beats_the_environment() {
        let k = keys(from_signup().with_api_key("code"), SIGNUP);
        assert_eq!(k.for_request("GET", "/v1/api/traces"), Some("code"));
        let k = keys(from_signup().with_api_key("code").with_read_key("mine"), SIGNUP);
        assert_eq!(k.for_request("GET", "/v1/api/traces"), Some("mine"));
        assert_eq!(k.for_request("POST", "/v1/api/experiments"), Some("code"));
        // The variable's own value, passed by hand, is still the variable's.
        let k = keys(from_signup().with_api_key("ingest"), SIGNUP);
        assert_eq!(k.for_request("GET", "/v1/api/traces"), Some("read"));
    }

    #[test]
    fn an_empty_variable_is_no_key() {
        let env = [("MCPD_API_KEY", "only"), ("MCPD_READ_KEY", "")];
        let config = Config::from_source(|name| {
            env.iter().find(|(k, _)| *k == name).map(|(_, v)| (*v).to_owned())
        });
        assert_eq!(keys(config, &env).for_request("GET", "/v1/api/traces"), Some("only"));
    }

    #[test]
    fn debug_output_shows_no_key() {
        assert!(!format!("{:?}", keys(from_signup(), SIGNUP)).contains("ingest"));
    }
}
