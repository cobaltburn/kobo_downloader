use crate::error::{Error, Result};
use serde::Deserialize;
use smol::Timer;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
use url::Url;

const POLL_INTERVAL: Duration = Duration::from_secs(1);
const POLL_TIMEOUT: Duration = Duration::from_secs(10);
const SIGN_IN_TIMEOUT: Duration = Duration::from_mins(5);
/// Failed polls in a row before giving up, so a network blip doesn't end the sign in.
const MAX_POLL_FAILURES: u32 = 10;

/// Waits for the user to activate the device. Returns `None` if they take too long.
pub async fn poll_activation(client: reqwest::Client, url: Url) -> Result<Option<UserInfo>> {
    let deadline = Instant::now() + SIGN_IN_TIMEOUT;
    let mut failures = 0;

    while Instant::now() < deadline {
        // Not `Timer::interval`, which fires every missed tick at once after a slow request.
        Timer::after(POLL_INTERVAL).await;

        let response = match poll_once(&client, &url).await {
            Ok(response) => response,
            Err(error) => {
                failures += 1;
                if failures >= MAX_POLL_FAILURES {
                    return Err(error.into());
                }
                log::warn!("Sign in poll failed ({failures}/{MAX_POLL_FAILURES}): {error}");
                continue;
            }
        };
        failures = 0;

        match (response.status.as_str(), response.redirect_url) {
            ("Complete", Some(url)) => return Ok(Some(parse_user_info(url)?)),
            ("Complete", None) => return Err(Error::error("Missing redirect url")),
            ("Pending", _) => (),
            _ => return Err(Error::error(format!("Invalid Status: {}", response.status))),
        };
    }

    Ok(None)
}

async fn poll_once(client: &reqwest::Client, url: &Url) -> reqwest::Result<PollResponse> {
    client
        .post(url.clone())
        .timeout(POLL_TIMEOUT)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}

pub fn parse_user_info(url: String) -> Result<UserInfo> {
    let url = Url::parse(&url)?;
    let pairs: HashMap<_, _> = url.query_pairs().collect();
    let email = pairs
        .get("email")
        .ok_or(Error::error("Url missing email"))?;
    let user_id = pairs
        .get("userId")
        .ok_or(Error::error("Url missing user id"))?;
    let user_key = pairs
        .get("userKey")
        .ok_or(Error::error("Url missing user key"))?;
    Ok(UserInfo {
        email: email.to_string(),
        user_key: user_key.to_string(),
        user_id: user_id.to_string(),
    })
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct PollResponse {
    pub status: String,
    pub redirect_url: Option<String>,
}

pub struct UserInfo {
    pub email: String,
    pub user_key: String,
    pub user_id: String,
}
