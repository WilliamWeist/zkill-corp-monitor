use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::Deserialize;
use toml::de;

use zkill_corp_monitor::ZkillCorpMonitorError;

#[derive(Deserialize, Debug)]
struct Config {
    corp_id: u64,
    discord_webhook: String,
}

fn main() -> Result<()> {
    let version: &str = env!("CARGO_PKG_VERSION");
    let config: Config = load_config().context("loading config")?;
    zkill_corp_monitor::monitor_corp_zkill_feed(config.corp_id, &config.discord_webhook, version)?;

    Ok(())
}

fn load_config() -> Result<Config> {
    let project_dir: ProjectDirs;
    match ProjectDirs::from("", "william_tools", "zkill_corp_monitor") {
        Some(directory) => project_dir = directory,
        None => {
            return Err(ZkillCorpMonitorError::OperatingSystemError(
                "No valid home directory found".to_string(),
            )
            .into());
        }
    }

    let project_config_dir: &Path = project_dir.config_dir();
    let project_config: PathBuf = project_config_dir.join("config.toml");
    match project_config.try_exists() {
        Ok(file_exist) => {
            if !file_exist {
                if let Err(error) = fs::create_dir_all(&project_config_dir) {
                    return Err(ZkillCorpMonitorError::IoError(error).into());
                }
                let file_data: String = String::from(
                    "corp_id = \n\
                    discord_webhook = \"\"\n",
                );
                if let Err(error) = fs::write(&project_config, file_data) {
                    return Err(ZkillCorpMonitorError::IoError(error).into());
                }
                let mut error_msg: String = String::from(
                    "Configuration file not found.\nEmpty config file generated here: ",
                );
                error_msg.push_str(project_config.to_str().unwrap());
                return Err(ZkillCorpMonitorError::MissingConfigError(error_msg).into());
            }
        }
        Err(error) => return Err(ZkillCorpMonitorError::IoError(error).into()),
    }
    let file_data: String;
    match fs::read_to_string(project_config) {
        Ok(data) => file_data = data,
        Err(error) => return Err(ZkillCorpMonitorError::IoError(error).into()),
    }
    let config: Config;
    let parser_result: Result<Config, de::Error> = toml::from_str(&file_data);
    match parser_result {
        Ok(parsed_config) => config = parsed_config,
        Err(error) => return Err(ZkillCorpMonitorError::ConfigError(error).into()),
    }

    Ok(config)
}
