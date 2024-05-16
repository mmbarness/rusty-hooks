#![feature(io_error_more)]
#![feature(result_option_inspect)]
#![feature(fs_try_exists)]
mod errors;
mod watcher;
mod runner;
mod scripts;
mod tracer;
mod utilities;

use std::path::{PathBuf, Path};
use clap::Parser;
use errors::watcher_errors::watcher_error::WatcherError;
use futures::future::try_join_all;
use runner::structs::Runner;
use scripts::structs::Scripts;
use tokio::sync::watch;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use watcher::structs::Watcher;
use utilities::{thread_types::{SpawnSender, UnsubscribeSender}, cli_args::CommandLineArgs};
use std::{error::Error, thread, time::Duration};
use tracing::{debug, error, info, info_span, span, trace, Instrument, Level};
use crate::{tracer::tracer::Tracer, utilities::set_process_lockfile::Lockfile};

#[tokio::main]
async fn main() {
    Tracer::on_load().unwrap();

    let args = CommandLineArgs::parse();
    info!("starting rusty hooks....");

    let config_path = match args.get_config_path() {
        Ok(c) => c,
        Err(e) => {
            debug!("{}", e.to_string());
            panic!()
        }
    };
    let config_path_clone = config_path.as_path();

    if let Err(e) = Lockfile::set(None, None) {
        debug!("{}", e.to_string());
        error!("unable to get a lock on the pid file. this is done to ensure only one instance is running at a time");
        panic!()
    };

    let runner = Runner::new().unwrap(); // if we cant get a runner up we should panic
    let script_task_spawn_channel = runner.spawn_channel.0.clone();
    let unsub_from_folder_channel = runner.unsubscribe_broadcast_channel.0.clone();

    let runner_task = runner.init();

    let watch_paths = match Scripts::all_watch_paths(&config_path) {
        Ok(p) => p,
        Err(e) => {
            error!("{}", e.to_string());
            panic!()
        }
    };

    let watchers:Vec<_> = watch_paths.iter().map(|watch_path| {
        initialize_watchers(watch_path, config_path_clone, script_task_spawn_channel.clone(), unsub_from_folder_channel.clone())
    }).collect();

    let awaited_watchers = try_join_all(watchers);

    tokio::select! {
        a = runner_task => {
            match a {
                Ok(_) => {
                    info!("runner task exited, cleaning up other tasks and exiting")
                },
                Err(e) => {
                    error!("runner task failed: {}", e);
                    info!("cleaning up other tasks and exiting");
                }
            }
        },
        b = awaited_watchers => {
            match b {
                Ok(_) => {
                    info!("event watcher tasks exited, cleaning up other tasks and exiting")
                },
                Err(e) => {
                    error!("event watchers failed: {}", e);
                    info!("cleaning up other tasks and exiting");
                }
            }
        }
    }
}

async fn initialize_watchers(watch_path:&PathBuf, scripts_config_path: &Path, spawn_channel: SpawnSender, unsubscribe_channel: UnsubscribeSender) -> Result<(), WatcherError>{
    let watcher_scripts = match Scripts::by_watch_path(watch_path, scripts_config_path) {
        Ok(s) => s,
        Err(e) => {
            error!("error loading configs: {}", e);
            panic!()
        }
    };

    let watcher = Watcher::new()?;

    span!(Level::INFO, "watcher");
    let span: tracing::Span = info_span!("watcher");
    let watch_path_string = watch_path.as_os_str().to_str().clone().unwrap_or("bad path").to_string();
    span.set_attribute("path", watch_path_string);
    let instrumented_watcher = watcher.start(
        spawn_channel, unsubscribe_channel,
        watch_path.clone(),
        &watcher_scripts
    ).await?.instrument(span);

    Ok(instrumented_watcher.inner().clone())
}
