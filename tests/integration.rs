use listy::config::Config;
use listy::pipeline::{parse_every, run_hook, run_once};
use std::time::Duration;

#[tokio::test]
async fn run_once_writes_ranked_wordlist() {
    let dir = std::env::temp_dir().join(format!("listy-it-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let feed_path = std::fs::canonicalize("tests/fixtures/sample_rss.xml").unwrap();
    let feed = format!("file://{}", feed_path.display());

    let mut cfg = Config::default();
    cfg.output.path = dir.join("wordlist.txt");
    cfg.state.path = dir.join("state.json");
    cfg.rss.enabled = true;
    cfg.rss.feeds = vec![feed];
    cfg.assetnote.enabled = false;
    cfg.x_trends.enabled = false;

    run_once(&cfg).await.unwrap();

    let body = std::fs::read_to_string(&cfg.output.path).unwrap();
    assert!(body.lines().next().is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn watch_duration_parses_humantime() {
    assert_eq!(parse_every("1h30m").unwrap(), Duration::from_secs(5400));
}

#[test]
fn hook_nonzero_exit_is_err_but_caught_by_watch() {
    assert!(run_hook("exit 1").is_err());
}
