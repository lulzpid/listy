use serde::Deserialize;
use std::path::PathBuf;
use std::sync::OnceLock;

const MANIFESTS: [&str; 4] = ["automated", "kiterunner", "manual", "technologies"];

#[derive(Debug, Clone)]
pub struct ManifestRow {
    pub filename: String,
    pub download_url: String,
    pub date: f64,
}

#[derive(Deserialize)]
struct RawRow {
    #[serde(rename = "Filename")]
    filename: String,
    #[serde(rename = "Date")]
    date: f64,
    #[serde(rename = "Download")]
    download: String,
}

#[derive(Deserialize)]
struct RawManifest {
    data: Vec<RawRow>,
}

fn href_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"href='([^']+)'").unwrap())
}

pub fn parse_manifest(json: &str) -> anyhow::Result<Vec<ManifestRow>> {
    let raw: RawManifest = serde_json::from_str(json)?;
    let rows = raw
        .data
        .into_iter()
        .filter_map(|r| {
            href_re()
                .captures(&r.download)
                .map(|c| ManifestRow {
                    filename: r.filename,
                    download_url: c[1].to_string(),
                    date: r.date,
                })
        })
        .collect();
    Ok(rows)
}

pub fn resolve_stem<'a>(rows: &'a [ManifestRow], stem: &str) -> Option<&'a ManifestRow> {
    if let Some(exact) = rows.iter().find(|r| r.filename == stem) {
        return Some(exact);
    }
    rows.iter()
        .filter(|r| r.filename.starts_with(stem))
        .max_by(|a, b| a.date.partial_cmp(&b.date).unwrap_or(std::cmp::Ordering::Equal))
}

pub fn exceeds_cap(content_length: Option<u64>, max_bytes: u64) -> bool {
    matches!(content_length, Some(len) if len > max_bytes)
}

pub struct AssetnoteSource {
    pub lists: Vec<String>,
    pub max_bytes: u64,
    pub cache_dir: PathBuf,
}

impl AssetnoteSource {
    async fn fetch_manifests(&self, client: &wreq::Client) -> Vec<ManifestRow> {
        let mut rows = Vec::new();
        for name in MANIFESTS {
            let url = format!("https://wordlists.assetnote.io/data/{name}.json");
            match client.get(&url).send().await {
                Ok(resp) => match resp.text().await {
                    Ok(text) => match parse_manifest(&text) {
                        Ok(mut r) => rows.append(&mut r),
                        Err(e) => tracing::warn!(manifest = name, error = %e, "manifest parse failed"),
                    },
                    Err(e) => tracing::warn!(manifest = name, error = %e, "manifest read failed"),
                },
                Err(e) => tracing::warn!(manifest = name, error = %e, "manifest fetch failed"),
            }
        }
        rows
    }

    async fn download(&self, client: &wreq::Client, row: &ManifestRow) -> anyhow::Result<Vec<String>> {
        let cache_path = self.cache_dir.join(&row.filename);
        let resp = client.get(&row.download_url).send().await?;
        if exceeds_cap(resp.content_length(), self.max_bytes) {
            anyhow::bail!("list {} exceeds max_bytes {}", row.filename, self.max_bytes);
        }
        let text = resp.text().await?;
        std::fs::create_dir_all(&self.cache_dir).ok();
        std::fs::write(&cache_path, &text).ok();
        Ok(text.lines().map(|l| l.to_string()).collect())
    }

    pub async fn base_lines(&self) -> Vec<Vec<String>> {
        let client = crate::http::client();
        let rows = self.fetch_manifests(&client).await;
        let mut out = Vec::new();
        for stem in &self.lists {
            match resolve_stem(&rows, stem) {
                Some(row) => match self.download(&client, row).await {
                    Ok(lines) => out.push(lines),
                    Err(e) => tracing::warn!(list = %stem, error = %e, "list download skipped"),
                },
                None => tracing::warn!(list = %stem, "no manifest row matches stem; skipping"),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../tests/fixtures/assetnote_manifest.json");

    #[test]
    fn parses_manifest_and_extracts_download_url() {
        let rows = parse_manifest(FIXTURE).unwrap();
        assert!(rows[0].download_url.starts_with("https://wordlists-cdn.assetnote.io/"));
    }

    #[test]
    fn stem_resolves_to_newest_dated_row() {
        let rows = parse_manifest(FIXTURE).unwrap();
        let r = resolve_stem(&rows, "httparchive_php").unwrap();
        assert_eq!(r.filename, "httparchive_php_2026_02_27.txt");
    }

    #[test]
    fn unknown_stem_resolves_to_none() {
        let rows = parse_manifest(FIXTURE).unwrap();
        assert!(resolve_stem(&rows, "nonexistent").is_none());
    }

    #[test]
    fn oversize_list_is_capped() {
        assert!(exceeds_cap(Some(100), 50));
        assert!(!exceeds_cap(Some(10), 50));
        assert!(!exceeds_cap(None, 50));
    }

    #[tokio::test]
    #[ignore = "live network"]
    async fn live_smoke_fetches_manifest_rows() {
        let s = AssetnoteSource {
            lists: vec![],
            max_bytes: 52_428_800,
            cache_dir: std::env::temp_dir().join("listy-test-cache"),
        };
        let client = crate::http::client();
        let rows = s.fetch_manifests(&client).await;
        assert!(!rows.is_empty());
    }
}
