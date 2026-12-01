use crate::search::{is_blocked_page, is_quoted, truncate_results, BlockedError, SearchResult};
use anyhow::Result;
use scraper::{Html, Selector};

/// Search DuckDuckGo with a shared client.
/// Uses the lite endpoint (lite.duckduckgo.com/lite/). DDG serves anti-bot
/// challenges for quoted queries, so only unquoted formats are searched and
/// they are sent as-is; quoted formats return an empty result set.
pub async fn search_with_config(query: &str, num_results: usize, client: &wreq::Client) -> Result<Vec<SearchResult>> {
    if is_quoted(query) {
        return Ok(Vec::new());
    }
    let encoded_query = urlencoding::encode(query);
    let url = format!("https://lite.duckduckgo.com/lite/?q={}", encoded_query);

    let response = client.get(&url).send().await?;

    if !response.status().is_success() {
        return Err(anyhow::anyhow!("DuckDuckGo search error: {}", response.status()));
    }

    let html = response.text().await?;

    if is_blocked_page(&html) {
        return Err(BlockedError { engine: "DuckDuckGo".to_string() }.into());
    }

    let document = Html::parse_document(&html);

    let mut results = Vec::new();

    // The lite layout renders results in a table: titles are <a class="result-link">
    // and snippets are <td class="result-snippet">. Fall back to older classes too.
    let title_selector = Selector::parse("a.result-link, a.result__a").unwrap();
    let snippet_selector = Selector::parse("td.result-snippet, a.result__snippet").unwrap();

    let links: Vec<(String, String)> = document
        .select(&title_selector)
        .map(|e| {
            let title = e.text().collect::<String>().trim().to_string();
            let href = e.value().attr("href").map(unwrap_ddg_url).unwrap_or_default();
            (title, href)
        })
        .collect();
    let snippets: Vec<String> = document
        .select(&snippet_selector)
        .map(|e| e.text().collect::<String>().trim().to_string())
        .collect();

    for (i, (title, url)) in links.iter().enumerate() {
        let snippet = snippets.get(i).cloned().unwrap_or_default();
        if !title.is_empty() || !snippet.is_empty() {
            results.push(SearchResult::new(
                title.clone(),
                snippet,
                "DuckDuckGo".to_string(),
                url.clone(),
            ));
        }
    }

    Ok(truncate_results(results, num_results))
}

/// DDG sometimes wraps result links as `//duckduckgo.com/l/?uddg=<urlencoded>`;
/// return the real destination when present.
fn unwrap_ddg_url(href: &str) -> String {
    if let Some((_, q)) = href.split_once('?') {
        for pair in q.split('&') {
            if let Some(v) = pair.strip_prefix("uddg=") {
                if let Ok(d) = urlencoding::decode(v) {
                    return d.into_owned();
                }
            }
        }
    }
    if let Some(rest) = href.strip_prefix("//") {
        return format!("https://{}", rest);
    }
    href.to_string()
}
