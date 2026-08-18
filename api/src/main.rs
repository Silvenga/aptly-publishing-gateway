use api::aptly::AptlyClient;
use api::config::CliArgs;
use clap::Parser;
use tracing_subscriber::EnvFilter;
use url::Url;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = CliArgs::parse();
    let bind = args.bind.parse()?;
    let aptly_url = Url::parse(&args.aptly_url)?;
    let config = args.resolve()?;
    let aptly = AptlyClient::new(aptly_url);

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    api::serve(config, bind, aptly).await
}
