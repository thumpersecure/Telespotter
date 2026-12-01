use serde::{Deserialize, Serialize};
use std::time::Duration;
use wreq_util::{Emulation, EmulationOS, EmulationOption};

/// Browser profile the HTTP client emulates. TLS (JA3/JA4), HTTP/2 settings and
/// default headers (including the User-Agent) all come from this one profile,
/// so no separate User-Agent override is applied.
pub const EMULATION_PROFILE: Emulation = Emulation::Chrome137;

/// Configuration for search requests
#[derive(Debug, Clone)]
pub struct SearchConfig {
    pub timeout_secs: u64,
}

impl Default for SearchConfig {
    fn default() -> Self {
        SearchConfig { timeout_secs: 10 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub title: String,
    pub snippet: String,
    pub source: String,
    #[serde(default)]
    pub url: String,
}

impl SearchResult {
    pub fn new(title: String, snippet: String, source: String, url: String) -> Self {
        SearchResult {
            title,
            snippet,
            source,
            url,
        }
    }
}

/// Create HTTP client with a custom timeout, emulating Chrome (TLS/HTTP2/headers).
pub fn create_client_with_timeout(timeout_secs: u64) -> anyhow::Result<wreq::Client> {
    let emulation = EmulationOption::builder()
        .emulation(EMULATION_PROFILE)
        .emulation_os(EmulationOS::Windows)
        .build();

    wreq::Client::builder()
        .emulation(emulation)
        .timeout(Duration::from_secs(timeout_secs))
        .pool_max_idle_per_host(5)
        .pool_idle_timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to build HTTP client: {}", e))
}

/// Create HTTP client from config
pub fn create_client_from_config(config: &SearchConfig) -> anyhow::Result<wreq::Client> {
    create_client_with_timeout(config.timeout_secs)
}

/// Return the query unchanged if it is already wrapped in double quotes,
/// otherwise wrap it for exact-phrase matching. Prevents `""..""` queries.
pub fn ensure_quoted(query: &str) -> String {
    if is_quoted(query) {
        query.to_string()
    } else {
        format!("\"{}\"", query)
    }
}

/// True if the query is already wrapped in double quotes.
pub fn is_quoted(query: &str) -> bool {
    let q = query.trim();
    q.len() >= 2 && q.starts_with('"') && q.ends_with('"')
}

/// Keep at most `n` results.
pub fn truncate_results(mut results: Vec<SearchResult>, n: usize) -> Vec<SearchResult> {
    results.truncate(n);
    results
}

/// Detect common block / CAPTCHA / consent-wall pages that return HTTP 200 but
/// contain no real results. Returns true if the body looks like a block page.
pub fn is_blocked_page(body: &str) -> bool {
    let lower = body.to_lowercase();
    const INDICATORS: &[&str] = &[
        "captcha",
        "unusual traffic",
        "detected unusual activity",
        "consent.google",
        "/sorry/",
        "are you a robot",
        "verify you are a human",
        "please verify you're a human",
        "our systems have detected",
        "automated queries",
        "enablejs",
        // DuckDuckGo anti-bot challenge (served with HTTP 202 to hosting IPs)
        "anomaly.js",
        "anomaly-modal",
        "challenge-form",
    ];
    INDICATORS.iter().any(|i| lower.contains(i))
}

/// Error returned when an engine appears to have served a block/CAPTCHA page.
#[derive(Debug)]
pub struct BlockedError {
    pub engine: String,
}

impl std::fmt::Display for BlockedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} appears to have blocked the request (CAPTCHA / consent / unusual-traffic page)", self.engine)
    }
}

impl std::error::Error for BlockedError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_blocked_page_detects_indicators() {
        assert!(is_blocked_page("Please complete the CAPTCHA to continue"));
        assert!(is_blocked_page("Our systems have detected unusual traffic"));
        assert!(is_blocked_page("<form id=\"challenge-form\" action=\"//duckduckgo.com/anomaly.js\">"));
    }

    #[test]
    fn test_is_blocked_page_allows_normal_content() {
        assert!(!is_blocked_page("<div class=\"g\"><h3>John Doe - 555-1234</h3></div>"));
        assert!(!is_blocked_page("No results found for that query"));
    }

    #[test]
    fn test_create_client_builds_ok() {
        assert!(create_client_with_timeout(10).is_ok());
    }

    #[test]
    fn test_quoting_not_doubled() {
        assert_eq!(ensure_quoted("215-555-1234"), "\"215-555-1234\"");
        assert_eq!(ensure_quoted("\"215-555-1234\""), "\"215-555-1234\"");
        assert_eq!(ensure_quoted("\"+1 215-555-1234\""), "\"+1 215-555-1234\"");
        assert!(!ensure_quoted("\"215.555.1234\"").starts_with("\"\""));
        assert!(is_quoted("\"x\""));
        assert!(!is_quoted("\""));
        assert!(!is_quoted("(215) 555-1234"));
    }

    #[test]
    fn test_truncate_results() {
        let mk = |i: usize| SearchResult::new(format!("t{}", i), String::new(), "X".into(), String::new());
        let r: Vec<SearchResult> = (0..8).map(mk).collect();
        assert_eq!(truncate_results(r.clone(), 5).len(), 5);
        assert_eq!(truncate_results(r.clone(), 20).len(), 8);
        assert_eq!(truncate_results(r, 0).len(), 0);
    }
}
