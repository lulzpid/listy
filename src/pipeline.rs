use crate::compose::{compose, write_atomic};
use crate::config::Config;
use crate::sources::assetnote::AssetnoteSource;
use crate::sources::rss::RssSource;
use crate::sources::xtrends::XTrendsSource;
use crate::sources::{fetch_all, Source};
use crate::state::State;
use crate::tokenize::{default_stopwords, tokenize};
use chrono::Utc;
use std::time::Duration;

pub fn parse_every(s: &str) -> anyhow::Result<Duration> {
    Ok(humantime::parse_duration(s)?)
}

pub fn run_hook(cmd: &str) -> anyhow::Result<()> {
    run_hook_timeout(cmd, Duration::from_secs(60))
}

pub fn run_hook_timeout(cmd: &str, limit: Duration) -> anyhow::Result<()> {
    use std::process::Command;
    use std::time::Instant;

    let mut child = Command::new("sh").arg("-c").arg(cmd).spawn()?;
    let deadline = Instant::now() + limit;
    loop {
        if let Some(status) = child.try_wait()? {
            if status.success() {
                return Ok(());
            }
            anyhow::bail!("hook exited with status {status}");
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            // kills the sh wrapper only; descendants it already spawned may outlive this
            anyhow::bail!("hook timed out after {limit:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

pub async fn run_once(cfg: &Config) -> anyhow::Result<()> {
    let mut sources: Vec<Box<dyn Source>> = Vec::new();
    if cfg.rss.is_enabled() {
        sources.push(Box::new(RssSource { feeds: cfg.rss.feeds.clone() }));
    }
    if cfg.x_trends.enabled && !cfg.x_trends.locations.is_empty() {
        sources.push(Box::new(XTrendsSource { locations: cfg.x_trends.locations.clone() }));
    }

    let base_fut = async {
        if cfg.assetnote.is_enabled() {
            AssetnoteSource {
                lists: cfg.assetnote.lists.clone(),
                max_bytes: cfg.assetnote.max_bytes,
                cache_dir: cfg.assetnote.cache_dir.clone(),
            }
            .base_lines()
            .await
        } else {
            Vec::new()
        }
    };
    let (raw, base) = tokio::join!(fetch_all(&sources), base_fut);

    let mut state = match State::load(&cfg.state.path) {
        Ok(s) => s,
        Err(e) => {
            if cfg.state.path.exists() {
                tracing::warn!(path = ?cfg.state.path, error = %e,
                    "state file unreadable; starting fresh this run");
            }
            State::default()
        }
    };
    let stopwords = default_stopwords();
    let mut keep_case_extra: Vec<String> = Vec::new();
    for rt in &raw {
        for tok in tokenize(&rt.text, &cfg.tokenize, &stopwords) {
            if cfg.tokenize.keep_case && tok.chars().any(|c| c.is_ascii_uppercase()) {
                keep_case_extra.push(tok);
            } else {
                state.merge(&tok, rt.observed_at);
            }
        }
    }
    state.prune(cfg.state.retain_days, Utc::now());
    if let Err(e) = state.save(&cfg.state.path) {
        tracing::warn!(path = ?cfg.state.path, error = %e, "failed to persist state");
    }

    let ranked = state.ranked();
    let lines = compose(&ranked, &base, &keep_case_extra);
    write_atomic(&cfg.output.path, &lines)?;
    Ok(())
}

pub async fn watch(cfg: &Config, every: Duration, on_update: Option<&str>) {
    loop {
        match run_once(cfg).await {
            Ok(()) => {
                if let Some(cmd) = on_update {
                    if let Err(e) = run_hook(cmd) {
                        tracing::warn!(error = %e, "on-update hook failed");
                    }
                }
            }
            Err(e) => tracing::error!(error = %e, "run failed; continuing to next tick"),
        }
        tokio::time::sleep(every).await;
    }
}
