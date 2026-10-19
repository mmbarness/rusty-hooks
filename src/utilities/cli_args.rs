use super::traits::Utilities;
use crate::errors::command_line_errors::enums::CommandLineError;
use clap::Parser;
use itertools::Itertools;
use log::{debug, LevelFilter};
use std::{net::SocketAddr, path::PathBuf};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct CommandLineArgs {
    /// level of logging
    #[arg(short, long, default_value = "error")]
    pub log_level: LevelFilter,
    /// path to configuration file - required
    #[arg(short, long)]
    pub script_folder: PathBuf,
    /// address for the usenet webhook server
    #[arg(long, default_value = "0.0.0.0:8123")]
    pub usenet_webhook_bind: SocketAddr,
    /// disable the usenet webhook server
    #[arg(long, default_value_t = false)]
    pub disable_usenet_webhook: bool,
    /// SSH user on the remote download gateway
    #[arg(long, default_value = "media")]
    pub download_gateway_user: String,
    /// Tailscale IP or hostname of the remote download gateway
    #[arg(long, default_value = "100.107.172.34")]
    pub download_gateway_host: String,
    /// SSH key used to pull from the remote download gateway
    #[arg(long, default_value = "/home/mmbarnes/.ssh/download-gateway_pull")]
    pub download_gateway_key: PathBuf,
    /// remote root containing completed SABnzbd category folders
    #[arg(long, default_value = "/srv/usenet/downloads/complete")]
    pub usenet_remote_complete_root: PathBuf,
    /// local staging root used before atomically moving into watched folders
    #[arg(long, default_value = "/media/wd_red/.usenet-transfer-staging")]
    pub usenet_staging_root: PathBuf,
    /// SQLite database used for durable usenet webhook jobs
    #[arg(
        long,
        default_value = "/media/wd_red/.usenet-transfer-staging/rusty-hooks-usenet-queue.sqlite3"
    )]
    pub usenet_queue_db: PathBuf,
    /// maximum number of concurrent category pull workers (clamped to 1..=3)
    #[arg(long, default_value_t = 2)]
    pub usenet_max_concurrent_pulls: usize,
    /// seconds between sweeps that queue a pull for every category, so jobs whose webhook
    /// never arrived still get pulled (0 disables)
    #[arg(long, default_value_t = 900)]
    pub usenet_sweep_interval_secs: u64,
    /// keep completed remote jobs on the download gateway after successful local pull
    #[arg(long, default_value_t = false)]
    pub disable_usenet_remote_cleanup: bool,
    /// append usenet events to this JSONL log
    #[arg(
        long,
        default_value = "/media/wd_red/.usenet-transfer-staging/rusty-hooks-events.jsonl"
    )]
    pub usenet_event_log: PathBuf,
    /// disable the local usenet event JSONL log
    #[arg(long, default_value_t = false)]
    pub disable_usenet_event_log: bool,
    /// optional HTTP endpoint that receives usenet event JSON payloads
    #[arg(long)]
    pub usenet_event_webhook_url: Option<String>,
}

impl Utilities for CommandLineArgs {}

impl CommandLineArgs {
    pub fn get_config_path(&self) -> Result<PathBuf, CommandLineError> {
        let possible_config_error = CommandLineError::ScriptConfigError(
            "unable to verify script configuration file".to_string(),
        );
        let config_path = self.script_folder.clone();
        let config_path_str = config_path.to_str().unwrap_or("");
        debug!("config path: {}", config_path_str);
        let config_dir = config_path.canonicalize()?.read_dir()?;
        let config_dir_files = config_dir.collect_vec();
        if !Self::dir_contains_file_type(&config_dir_files, &"yml".to_string()) {
            return Err(possible_config_error);
        }
        let config_file = Self::get_first_of_file_type(&config_dir_files, &"yml".to_string())
            .ok_or(possible_config_error)?;
        Ok(config_file)
    }
}
