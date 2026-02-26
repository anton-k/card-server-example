use crate::server::types::server::Logger;
use tracing;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub struct MockLogger {}

impl Default for MockLogger {
    fn default() -> Self {
        init_tracing();
        MockLogger {}
    }
}

impl Logger for MockLogger {
    fn log(&self, msg: String) {
        tracing::info!(msg);
    }
}

fn init_tracing() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}
