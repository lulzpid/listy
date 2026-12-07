use crate::sources::Source;
use crate::term::{RawTerm, SourceId};
use chrono::Utc;
use scraper::{Html, Selector};

fn extract(html: &str, css: &str) -> Vec<String> {
    let doc = Html::parse_document(html);
    let sel = match Selector::parse(css) {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };
    doc.select(&sel)
        .map(|el| {
            el.text()
                .collect::<String>()
                .trim()
                .trim_start_matches('#')
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn parse_getdaytrends(html: &str) -> Vec<String> {
    extract(html, "a.string")
}

pub fn parse_trends24(html: &str) -> Vec<String> {
    extract(html, "a.trend-link")
}

pub struct XTrendsSource {
    pub locations: Vec<String>,
}

impl XTrendsSource {
    async fn fetch_location(&self, client: &wreq::Client, loc: &str) -> Vec<String> {
        let gdt = format!("https://getdaytrends.com/{loc}/");
        if let Ok(resp) = client.get(&gdt).send().await {
            if let Ok(text) = resp.text().await {
                let names = parse_getdaytrends(&text);
                if !names.is_empty() {
                    return names;
                }
            }
        }
        let t24 = format!("https://trends24.in/{loc}/");
        if let Ok(resp) = client.get(&t24).send().await {
            if let Ok(text) = resp.text().await {
                return parse_trends24(&text);
            }
        }
        Vec::new()
    }
}

#[async_trait::async_trait]
impl Source for XTrendsSource {
    fn id(&self) -> SourceId {
        SourceId::XTrends
    }

    async fn fetch(&self) -> anyhow::Result<Vec<RawTerm>> {
        let client = crate::http::client();
        let now = Utc::now();
        let mut out = Vec::new();
        for loc in &self.locations {
            let names = self.fetch_location(&client, loc).await;
            for text in names {
                out.push(RawTerm { text, source: SourceId::XTrends, observed_at: now });
            }
        }
        if out.is_empty() {
            anyhow::bail!("x-trends: no trends from any provider for configured locations");
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn getdaytrends_parse_strips_hash() {
        let v = parse_getdaytrends(include_str!("../../tests/fixtures/getdaytrends.html"));
        assert!(v.contains(&"Election".to_string()));
        assert!(!v.iter().any(|s| s.starts_with('#')));
    }

    #[test]
    fn trends24_fallback_parses() {
        let v = parse_trends24(include_str!("../../tests/fixtures/trends24.html"));
        assert!(!v.is_empty());
        assert!(v.contains(&"HereWeGo".to_string()));
    }

    #[tokio::test]
    #[ignore = "live network"]
    async fn live_smoke_fetches_trends() {
        let s = XTrendsSource { locations: vec!["united-states".into()] };
        let out = s.fetch().await.unwrap();
        assert!(!out.is_empty());
    }
}
