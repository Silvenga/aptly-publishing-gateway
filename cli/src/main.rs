use clap::{Parser, Subcommand};
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(name = "aptly-publish", about = "Publish packages to an Aptly gateway")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Publish {
        #[arg(long)]
        file: PathBuf,
        #[arg(long)]
        dist: String,
        #[arg(long, env = "APTLY_PUBLISH_URL")]
        url: String,
        #[arg(long, env = "APTLY_PUBLISH_TOKEN")]
        key: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();

    match cli.command {
        Command::Publish {
            file,
            dist,
            url,
            key,
        } => publish(file, &dist, &url, &key).await,
    }
}

async fn publish(_file: PathBuf, _dist: &str, _url: &str, _key: &str) -> anyhow::Result<()> {
    anyhow::bail!("publish is not yet implemented - this is a scaffold")
}
