use clap::Parser;
use listy::cli::{Cli, Cmd, SourcesAction};
use listy::config::Config;
use listy::pipeline;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Generate { config, output, watch, on_update } => {
            let mut cfg = Config::load(&config)?;
            if let Some(o) = output {
                cfg.output.path = o;
            }
            match watch {
                Some(w) => {
                    let every = pipeline::parse_every(&w)?;
                    pipeline::watch(&cfg, every, on_update.as_deref()).await;
                }
                None => {
                    pipeline::run_once(&cfg).await?;
                    if let Some(cmd) = on_update.as_deref() {
                        pipeline::run_hook(cmd)?;
                    }
                }
            }
        }
        Cmd::Sources { action: SourcesAction::List } => {
            for s in ["rss", "assetnote", "x-trends"] {
                println!("{s}");
            }
        }
    }
    Ok(())
}
