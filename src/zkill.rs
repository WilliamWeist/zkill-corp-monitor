use std::{thread, time::Duration};

use anyhow::{Context, Result};
use reqwest::blocking::{Client, Response};
use serde::Deserialize;
use serde_json;

use crate::{ZkillCorpMonitorError, push_to_discord};

const R2Z2_STARTING_SEQUENCE: &str = "https://r2z2.zkillboard.com/ephemeral/sequence.json";
const R2Z2_DATA: &str = "https://r2z2.zkillboard.com/ephemeral/";
const ZKILL_URL: &str = "https://zkillboard.com/kill/";
const SUCCESS_RATE_LIMIT: u64 = 100; //millisecond | 10 req/s | 1s/10request = 0.01s = 100ms
pub(crate) const ERROR_RATE_LIMIT: u64 = 6; //second | zkill spec ask to sleep minimum 6s

#[derive(Deserialize, Debug, Clone)]
struct R2z2Sequence {
    pub sequence: u64,
}

#[derive(Deserialize, Debug, Clone)]
struct ZkillData {
    killmail_id: Option<u64>,
    esi: Option<EsiData>,
}

#[derive(Deserialize, Debug, Clone)]
struct EsiData {
    attackers: Option<Vec<Entity>>,
    victim: Option<Entity>,
}

#[derive(Deserialize, Debug, Clone)]
struct Entity {
    corporation_id: Option<u64>,
}

pub(super) fn get_r2z2_sequence(client: &Client) -> Result<u64> {
    let response: Response = client
        .get(R2Z2_STARTING_SEQUENCE)
        .send()
        .context("when sending starting sequence request")?;
    let response_status: reqwest::StatusCode = response.status();
    let response_body: String;
    match response.text() {
        Ok(body) => response_body = body,
        Err(error) => return Err(error.into()),
    }
    if response_status.is_client_error() || response_status.is_server_error() {
        return Err(ZkillCorpMonitorError::R2Z2HTTPError(
            R2Z2_STARTING_SEQUENCE.to_string(),
            response_status.to_string(),
            response_body,
        )
        .into());
    }
    let r2z2_sequence: R2z2Sequence;

    match serde_json::from_str(&response_body) {
        Ok(json) => r2z2_sequence = json,
        Err(error) => {
            return Err(ZkillCorpMonitorError::R2Z2SchemaError(error).into());
        }
    }

    Ok(r2z2_sequence.sequence)
}

pub(super) fn monitor_r2z2(
    client: &Client,
    corp_id: u64,
    sequence: &mut u64,
    discord_webhook: &str,
) -> Result<()> {
    loop {
        let url: String = R2Z2_DATA.to_string() + &sequence.to_string() + ".json";
        let response: Response = client
            .get(&url)
            .send()
            .with_context(|| format!("when sending sequence request: {}", &url))?;
        let response_status: reqwest::StatusCode = response.status();
        let response_body: String;
        match response.text() {
            Ok(body) => response_body = body,
            Err(error) => return Err(error.into()),
        }
        if response_status.as_u16() == 404 {
            thread::sleep(Duration::from_secs(ERROR_RATE_LIMIT));
        } else if response_status.is_success() {
            let zkill_data: ZkillData;
            match serde_json::from_str(&response_body) {
                Ok(json) => zkill_data = json,
                Err(error) => {
                    return Err(ZkillCorpMonitorError::R2Z2SchemaError(error).into());
                }
            }
            if is_corp_killmail(&zkill_data, corp_id) {
                if let Some(killmail_id) = zkill_data.killmail_id {
                    let killmail_url: String =
                        ZKILL_URL.to_string() + &killmail_id.to_string() + "/";
                    push_to_discord(&killmail_url, discord_webhook)?;
                }
            }
            *sequence += 1;
            thread::sleep(Duration::from_millis(SUCCESS_RATE_LIMIT));
        } else {
            return Err(ZkillCorpMonitorError::R2Z2HTTPError(
                url,
                response_status.to_string(),
                response_body,
            )
            .into());
        }
    }
}

fn is_corp_killmail(zkill_data: &ZkillData, corp_id: u64) -> bool {
    if let Some(esi) = &zkill_data.esi {
        if let Some(victim) = &esi.victim {
            if let Some(victim_corp_id) = victim.corporation_id {
                if victim_corp_id == corp_id {
                    return true;
                }
            }
        }

        if let Some(attackers) = &esi.attackers {
            for attacker in attackers {
                if let Some(attacker_corp_id) = attacker.corporation_id {
                    if attacker_corp_id == corp_id {
                        return true;
                    }
                }
            }
        }
    }

    false
}
