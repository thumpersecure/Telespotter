use crate::search::{ensure_quoted, truncate_results, SearchResult};
use anyhow::Result;
use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize)]
struct GoogleApiResponse {
    items: Option<Vec<GoogleSearchItem>>,
}

#[derive(Debug, Deserialize)]
struct GoogleSearchItem {
    title: String,
    snippet: Option<String>,
    link: Option<String>,
}

/// Google CSE credentials from the environment, if both are set and non-empty.
pub fn api_credentials() -> Option<(String, String)> {
    let key = env::var("GOOGLE_API_KEY").ok().filter(|v| !v.trim().is_empty())?;
    let cx = env::var("GOOGLE_SEARCH_ENGINE_ID").ok().filter(|v| !v.trim().is_empty())?;
    Some((key, cx))
}

/// Search Google via the Custom Search JSON API. Google's HTML results page now
/// requires JavaScript, so HTML scraping was removed in 3.0.0. Callers should
/// check `api_credentials()` first; without keys this returns an empty set.
pub async fn search_with_config(query: &str, num_results: usize, client: &wreq::Client) -> Result<Vec<SearchResult>> {
    match api_credentials() {
        Some((key, cx)) => search_with_api(query, num_results, &key, &cx, client).await,
        None => Ok(Vec::new()),
    }
}

/// Search using Google Custom Search API with a shared client
async fn search_with_api(
    query: &str,
    num_results: usize,
    api_key: &str,
    cx: &str,
    client: &wreq::Client,
) -> Result<Vec<SearchResult>> {
    // Exact phrase matching; already-quoted formats are sent unchanged.
    let q = ensure_quoted(query);
    let encoded_query = urlencoding::encode(&q);

    // API max is 10 per request (and at least 1).
    let num = num_results.clamp(1, 10);
    let url = format!(
        "https://www.googleapis.com/customsearch/v1?key={}&cx={}&q={}&num={}",
        api_key, cx, encoded_query, num
    );

    let response = client.get(&url).send().await?;

    if !response.status().is_success() {
        return Err(anyhow::anyhow!("Google API error: {}", response.status()));
    }

    let api_response: GoogleApiResponse = response.json().await?;

    let results = api_response
        .items
        .unwrap_or_default()
        .into_iter()
        .map(|item| {
            SearchResult::new(
                item.title,
                item.snippet.unwrap_or_default(),
                "Google".to_string(),
                item.link.unwrap_or_default(),
            )
        })
        .collect();

    Ok(truncate_results(results, num_results))
}
