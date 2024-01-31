use std::{fs::File, io::Stdout, path::{Path, PathBuf}};
use directories::BaseDirs;
use log::LevelFilter;
use log4rs::{
    append::{
        console::{
            ConsoleAppender,
            Target
        },
        rolling_file::{
            RollingFileAppender,
            policy::compound::{
                CompoundPolicy,
                roll::fixed_window::FixedWindowRoller,
                trigger::size::SizeTrigger
            }
        },
    },
    config::{Appender, Config, Root},
    encode::pattern::PatternEncoder,
    filter::threshold::ThresholdFilter,
};
use tracing_subscriber::{layer, prelude::*, Registry};
use super::structs::TracerError;

pub struct Tracer {}

impl Tracer {
    fn linux_log_path() -> Option<PathBuf> {
        let log_path = Path::new("/home/mmbarnes/rusty-hooks/logs").to_path_buf();
        Some(log_path)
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

        let stdout_log = tracing_subscriber::fmt::layer()
            .pretty();
        let file_log = tracing_subscriber::fmt::layer()
            .with_writer(non_blocking);

        let subscriber = Registry::default()
            .with(stdout_log)
            .with(file_log);

        subscriber.init();

        Ok(())
    }
}
