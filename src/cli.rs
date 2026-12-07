use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "listy", about = "Current-events wordlist generator for ffuf content discovery")]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand)]
pub enum Cmd {
    Generate {
        #[arg(short, long, default_value = "listy.toml")]
        config: PathBuf,
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[arg(long, value_name = "DURATION")]
        watch: Option<String>,
        #[arg(long = "on-update", value_name = "CMD")]
        on_update: Option<String>,
    },
    Sources {
        #[command(subcommand)]
        action: SourcesAction,
    },
}

#[derive(Subcommand)]
pub enum SourcesAction {
    List,
}
