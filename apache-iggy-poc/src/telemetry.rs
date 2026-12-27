use tracing::Span;
use tracing_subscriber::EnvFilter;

const DEFAULT_FILTER: &str = "warn,apache_iggy_poc=info";

pub fn init() {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_FILTER));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();
}

pub fn role_span(role: &str) -> Span {
    tracing::info_span!("shop", role)
}
