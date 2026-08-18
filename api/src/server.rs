use crate::aptly::AptlyClient;
use crate::auth::{AuthState, require_auth};
use crate::config::Config;
use crate::routes;
use axum::Router;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::signal::ctrl_c;
use tower_http::trace::TraceLayer;

pub async fn serve(config: Config, bind: SocketAddr, aptly: AptlyClient) -> anyhow::Result<()> {
    let auth_state = AuthState::new(config.api_keys)
        .map_err(|e| anyhow::anyhow!("invalid api key scope pattern: {e}"))?;

    let aptly = Arc::new(aptly);

    let public_routes = Router::new()
        .route("/health", get(routes::health))
        .with_state(aptly.clone());

    let protected_routes = Router::new()
        .route("/api/v1/publish", post(routes::publish))
        .layer(from_fn_with_state(auth_state, require_auth))
        .with_state(aptly);

    let app = Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .layer(TraceLayer::new_for_http());

    let listener = TcpListener::bind(bind).await?;
    tracing::info!(addr = %bind, "server listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let interrupt = async {
        ctrl_c().await.expect("installing Ctrl+C handler");
    };

    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let terminate = async {
            signal(SignalKind::terminate())
                .expect("installing SIGTERM handler")
                .recv()
                .await;
        };
        tokio::select! {
            _ = interrupt => {},
            _ = terminate => {},
        }
    }

    #[cfg(not(unix))]
    {
        let terminate = std::future::pending::<()>();
        tokio::select! {
            _ = interrupt => {},
            _ = terminate => {},
        }
    }
}
