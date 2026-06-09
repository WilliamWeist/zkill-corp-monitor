use std::{io, thread, time::Duration};

use anyhow::Result;
use discord_webhook_rs::{Error, Webhook};
use reqwest::blocking::Client;
use serde_json;
use thiserror::Error;
use toml::de;

mod zkill;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ZkillCorpMonitorError {
    #[error("Config error: {0}")]
    MissingConfigError(String),

    #[error("Config parsing error")]
    ConfigError(#[from] de::Error),

    #[error("ZKILL API sending garbage on: {0}\nStatusCode: {1}\nResponse:{2}")]
    R2Z2HTTPError(String, String, String),

    #[error("R2Z2 parsing error")]
    R2Z2SchemaError(#[from] serde_json::Error),

    #[error("Error when sending data to the discord webhook: {0:#?}")]
    WebhookError(Error),

    #[error("OS level error: {0}")]
    OperatingSystemError(String),

    #[error("I/O error")]
    IoError(#[from] io::Error),
}

pub fn monitor_corp_zkill_feed(
    corp_id: u64,
    discord_webhook: &str,
    app_version: &str,
) -> Result<()> {
    let mut user_agent: String = String::from("zkill_corp_monitor/");
    user_agent.push_str(app_version);
    user_agent.push_str(" (discord: william_weist)");
    let client: Client = Client::builder().user_agent(user_agent).build()?;
    let mut sequence: u64 = zkill::get_r2z2_sequence(&client)?;
    loop {
        if let Err(error) = zkill::monitor_r2z2(&client, corp_id, &mut sequence, discord_webhook) {
            eprintln!("{sequence} - error: {error}");
            thread::sleep(Duration::from_secs(zkill::ERROR_RATE_LIMIT));
        }
    }
}

pub(crate) fn push_to_discord(killmail_url: &str, discord_webhook: &str) -> Result<()> {
    if let Err(error) = Webhook::new(discord_webhook).content(killmail_url).send() {
        return Err(ZkillCorpMonitorError::WebhookError(error).into());
    }

    Ok(())
}
