use crate::search::{ensure_quoted, is_blocked_page, truncate_results, BlockedError, SearchResult};
use anyhow::Result;
use base64::Engine as _;
use scraper::{Html, Selector};

/// Search Bing with a shared client. Bing handles both quoted and unquoted
/// formats; already-quoted formats are sent unchanged (no double quoting).
pub async fn search_with_config(query: &str, num_results: usize, client: &wreq::Client) -> Result<Vec<SearchResult>> {
    let q = ensure_quoted(query);
    let encoded_query = urlencoding::encode(&q);
    let url = format!(
        "https://www.bing.com/search?q={}&count={}",
        encoded_query, num_results
    );

    let response = client.get(&url).send().await?;

    if !response.status().is_success() {
        return Err(anyhow::anyhow!("Bing search error: {}", response.status()));
    }

    let html = response.text().await?;

    if is_blocked_page(&html) {
        return Err(BlockedError { engine: "Bing".to_string() }.into());
    }

    Ok(truncate_results(parse_results(&html), num_results))
}

/// Parse Bing SERP HTML into results.
fn parse_results(html: &str) -> Vec<SearchResult> {
    let document = Html::parse_document(html);
    let mut results = Vec::new();

    let result_selector = Selector::parse("li.b_algo").unwrap();
    let title_selector = Selector::parse("h2").unwrap();
    let link_selector = Selector::parse("h2 a[href]").unwrap();
    let snippet_selector = Selector::parse("p").unwrap();

    for element in document.select(&result_selector) {
        let title = element
            .select(&title_selector)
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_default();

        let snippet = element
            .select(&snippet_selector)
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_default();

        let url = element
            .select(&link_selector)
            .next()
            .and_then(|a| a.value().attr("href"))
            .map(unwrap_bing_url)
            .unwrap_or_default();

        if !title.is_empty() || !snippet.is_empty() {
            results.push(SearchResult::new(title, snippet, "Bing".to_string(), url));
        }
    }

    results
}

/// Unwrap a Bing click-tracking redirect (`https://www.bing.com/ck/a?...&u=a1<base64url>...`)
/// to the real destination URL. Returns the input unchanged if it is not a
/// redirect or cannot be decoded.
pub fn unwrap_bing_url(href: &str) -> String {
    if !href.contains("bing.com/ck/a") {
        return href.to_string();
    }
    let query = match href.split_once('?') {
        Some((_, q)) => q,
        None => return href.to_string(),
    };
    for pair in query.split('&') {
        if let Some(val) = pair.strip_prefix("u=") {
            let val = urlencoding::decode(val).map(|c| c.into_owned()).unwrap_or_else(|_| val.to_string());
            if let Some(b64) = val.strip_prefix("a1") {
                let b64 = b64.trim_end_matches('=');
                if let Ok(bytes) = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(b64) {
                    if let Ok(decoded) = String::from_utf8(bytes) {
                        if decoded.starts_with("http://") || decoded.starts_with("https://") {
                            return decoded;
                        }
                    }
                }
            }
        }
    }
    href.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unwrap_bing_redirect() {
        // "https://example.com/page?a=1" base64url-encoded without padding
        let href = "https://www.bing.com/ck/a?!&&p=abc123&ptn=3&ver=2&u=a1aHR0cHM6Ly9leGFtcGxlLmNvbS9wYWdlP2E9MQ&ntb=1";
        assert_eq!(unwrap_bing_url(href), "https://example.com/page?a=1");
    }

    #[test]
    fn test_unwrap_bing_passthrough() {
        assert_eq!(unwrap_bing_url("https://example.com/x"), "https://example.com/x");
        let bad = "https://www.bing.com/ck/a?!&&p=abc&u=zzz&ntb=1";
        assert_eq!(unwrap_bing_url(bad), bad);
    }

    #[test]
    fn test_parse_results_populates_url() {
        let html = r#"<ol><li class="b_algo"><h2><a href="https://www.bing.com/ck/a?!&amp;&amp;p=x&amp;u=a1aHR0cHM6Ly9leGFtcGxlLmNvbS9wYWdlP2E9MQ&amp;ntb=1">Example</a></h2><p>snippet</p></li></ol>"#;
        let r = parse_results(html);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].url, "https://example.com/page?a=1");
    }
}
