#![allow(unused)]
use axum::{Router, http::header, response::IntoResponse, routing::get, serve::Listener};
use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};
use once_cell::sync::Lazy;
use tokio::net::TcpListener;
use tracing::{Level, info, subscriber};
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

/// register one global Subscriber
pub fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new("info,hyper=warn,tower=warn,axum=info"))
        .expect("init EnvFilter");

    fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .init();
}

/// liveness probe
async fn healthz() -> &'static str {
    "ok"
}

/// readiness probe
async fn readyz() -> &'static str {
    "ready"
}

/// singleton prometheusHandle
static PROM: Lazy<PrometheusHandle> = Lazy::new(|| {
    PrometheusBuilder::new()
        .install_recorder()
        .expect("install prometheus recorder")
});

/// prometheus metrics exporter
async fn metrics() -> impl IntoResponse {
    let body = PROM.render();
    // axum allows (HeaderMap, BodyLike) -> impl IntoResponse.
    (
        [(
            header::CONTENT_TYPE,
            "text/plain; version=0.0.4; charset=utf-8",
        )],
        body,
    )
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_tracing();

    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/metrics", get(metrics));

    let listener = TcpListener::bind("0.0.0.0:8080").await?;
    info!("edgepilot M0 listening on http://0.0.0.0:8080");
    axum::serve(listener, app).await?;
    Ok(())
}
