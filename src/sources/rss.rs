use crate::sources::Source;
use crate::term::{RawTerm, SourceId};
use chrono::{DateTime, Utc};

pub fn parse_feed(bytes: &[u8]) -> anyhow::Result<Vec<(String, DateTime<Utc>)>> {
    let feed = feed_rs::parser::parse(bytes)?;
    let now = Utc::now();
    let items = feed
        .entries
        .into_iter()
        .filter_map(|e| {
            e.title.map(|t| {
                let when = e
                    .published
                    .or(e.updated)
                    .and_then(|z| {
                        let ts = z.timestamp();
                        DateTime::from_timestamp(ts.as_second(), ts.subsec_nanosecond() as u32)
                    })
                    .unwrap_or(now);
                (t.content, when)
            })
        })
        .collect();
    Ok(items)
}

pub struct RssSource {
    pub feeds: Vec<String>,
}

impl RssSource {
    async fn fetch_one(&self, client: &wreq::Client, url: &str) -> anyhow::Result<Vec<RawTerm>> {
        let bytes: Vec<u8> = if let Some(path) = url.strip_prefix("file://") {
            std::fs::read(path)?
        } else {
            client.get(url).send().await?.bytes().await?.to_vec()
        };
        let items = parse_feed(&bytes)?;
        Ok(items
            .into_iter()
            .map(|(text, observed_at)| RawTerm { text, source: SourceId::Rss, observed_at })
            .collect())
    }
}

#[async_trait::async_trait]
impl Source for RssSource {
    fn id(&self) -> SourceId {
        SourceId::Rss
    }

    async fn fetch(&self) -> anyhow::Result<Vec<RawTerm>> {
        let client = crate::http::client();
        let mut out = Vec::new();
        for url in &self.feeds {
            match self.fetch_one(&client, url).await {
                Ok(mut v) => out.append(&mut v),
                Err(e) => tracing::warn!(feed = %url, error = %e, "feed failed; skipping"),
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rss_titles_and_dates() {
        let items = parse_feed(include_bytes!("../../tests/fixtures/sample_rss.xml")).unwrap();
        assert!(items.iter().any(|(t, _)| t == "Example Headline One"));
    }

    #[test]
    fn parses_atom_feed() {
        let items = parse_feed(include_bytes!("../../tests/fixtures/sample_atom.xml")).unwrap();
        assert!(!items.is_empty());
    }

    #[test]
    fn malformed_feed_is_error_not_panic() {
        assert!(parse_feed(b"not xml at all").is_err());
    }

    #[tokio::test]
    #[ignore = "live network"]
    async fn live_smoke_fetches_a_real_feed() {
        let s = RssSource { feeds: vec!["https://hnrss.org/frontpage".into()] };
        let out = s.fetch().await.unwrap();
        assert!(!out.is_empty());
    }
}
