use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    pub output: OutputCfg,
    pub state: StateCfg,
    pub tokenize: TokenizeCfg,
    pub rss: RssCfg,
    pub assetnote: AssetnoteCfg,
    pub x_trends: XTrendsCfg,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct OutputCfg {
    pub path: PathBuf,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct StateCfg {
    pub retain_days: u64,
    pub path: PathBuf,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct TokenizeCfg {
    pub min_len: usize,
    pub keep_case: bool,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct RssCfg {
    pub enabled: bool,
    pub feeds: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct AssetnoteCfg {
    pub enabled: bool,
    pub lists: Vec<String>,
    pub max_bytes: u64,
    pub cache_dir: PathBuf,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct XTrendsCfg {
    pub enabled: bool,
    pub locations: Vec<String>,
}

impl Default for OutputCfg {
    fn default() -> Self {
        Self { path: PathBuf::from("wordlist.txt") }
    }
}

impl Default for StateCfg {
    fn default() -> Self {
        Self { retain_days: 30, path: PathBuf::from(".listy-state.json") }
    }
}

impl Default for TokenizeCfg {
    fn default() -> Self {
        Self { min_len: 3, keep_case: false }
    }
}

impl Default for RssCfg {
    fn default() -> Self {
        Self { enabled: true, feeds: Vec::new() }
    }
}

impl Default for AssetnoteCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            lists: Vec::new(),
            max_bytes: 52_428_800,
            cache_dir: PathBuf::from(".listy-cache"),
        }
    }
}

impl Default for XTrendsCfg {
    fn default() -> Self {
        Self { enabled: false, locations: Vec::new() }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            output: OutputCfg::default(),
            state: StateCfg::default(),
            tokenize: TokenizeCfg::default(),
            rss: RssCfg::default(),
            assetnote: AssetnoteCfg::default(),
            x_trends: XTrendsCfg::default(),
        }
    }
}

impl RssCfg {
    pub fn is_enabled(&self) -> bool {
        self.enabled && !self.feeds.is_empty()
    }
}

impl AssetnoteCfg {
    pub fn is_enabled(&self) -> bool {
        self.enabled && !self.lists.is_empty()
    }
}

impl Config {
    pub fn load(path: &Path) -> anyhow::Result<Config> {
        let text = std::fs::read_to_string(path)?;
        let cfg = toml::from_str(&text)?;
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn loads_config_with_defaults_and_values() {
        let c = Config::load(Path::new("tests/fixtures/listy.toml")).unwrap();
        assert_eq!(c.state.retain_days, 30);
        assert_eq!(c.tokenize.min_len, 3);
        assert!(c.x_trends.enabled);
        assert_eq!(c.rss.feeds.len(), 2);
    }

    #[test]
    fn empty_feeds_means_rss_disabled() {
        let c = Config::load(Path::new("tests/fixtures/listy.toml")).unwrap();
        assert_eq!(c.rss.is_enabled(), !c.rss.feeds.is_empty());
    }

    #[test]
    fn missing_file_is_error() {
        assert!(Config::load(Path::new("tests/fixtures/nope.toml")).is_err());
    }
}
