use opentelemetry_sdk::trace::Tracer as OpenTelemetryTracer;
use tracing_opentelemetry::OpenTelemetryLayer;
use std::{error::Error, path::{Path, PathBuf}};
use tracing_subscriber::{prelude::*, Registry};
use super::structs::TracerError;

pub struct Tracer {}

impl Tracer {
    fn linux_log_path() -> Option<PathBuf> {
        let log_path = Path::new("/home/mmbarnes/rusty-hooks/logs").to_path_buf();
        Some(log_path)
    }

    fn opentelemetry_layer() -> Result<OpenTelemetryLayer<Registry, OpenTelemetryTracer>, Box<dyn Error + Send + Sync + 'static>> {
        let tracer: OpenTelemetryTracer = opentelemetry_jaeger::new_agent_pipeline()
            .with_service_name("rusty_hooks")
            .install_simple()?;
        let opentelemetry_layer: OpenTelemetryLayer<Registry, OpenTelemetryTracer> = tracing_opentelemetry::layer().with_tracer(tracer);
        Ok(opentelemetry_layer)
    }

    pub fn on_load() -> Result<(), TracerError> {
        let file_path = Self::linux_log_path();
        // install global collector configured based on RUST_LOG env var.
        // tracing_subscriber::fmt::init();
        let file_appender = tracing_appender::rolling::hourly(
            "/home/mmbarnes/rusty-hooks/logs",
            "rusty-hooks.log"
        );
        let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

        let stdout_layer = tracing_subscriber::fmt::layer()
            .pretty();
        let file_layer = tracing_subscriber::fmt::layer()
            .with_writer(non_blocking);

        let opentelemetry_layer = Self::opentelemetry_layer().unwrap();

        let subscriber = Registry::default()
            .with(opentelemetry_layer)
            .with(stdout_layer)
            .with(file_layer);

        subscriber.init();

        Ok(())
    }
}
