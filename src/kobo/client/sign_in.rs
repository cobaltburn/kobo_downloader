//! Signing in by activating the device on the web: the user scans a QR code
//! (or enters a code), and the app polls until they've finished.

use crate::{
    error::{Error, Result},
    kobo::{
        Client,
        constants::{
            AFFILIATE, APPLICATION_VERSION, DEFAULT_PLATFORM_ID, DEVICE_OS, DEVICE_OS_VERSION,
        },
        parse::{SignInPage, parse_sign_in_page},
    },
};
use bytes::Bytes;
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

pub struct SignInSession {
    pub qr_code: Bytes,
    pub code: String,
    pub poll_url: Url,
}

pub struct UserInfo {
    pub email: String,
    pub user_key: String,
    pub user_id: String,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
struct PollResponse {
    status: String,
    redirect_url: Option<String>,
}

impl Client {
    pub async fn start_sign_in(&self) -> Result<SignInSession> {
        let html = self.activate_on_web().await?;
        let SignInPage { poll, qr, code } = parse_sign_in_page(&html)?;
        let poll_url = Url::parse(&self.resources.sign_in_page)?.join(&poll)?;
        let qr_code = self.get_qr_code(&qr).await?;

        Ok(SignInSession {
            qr_code,
            code,
            poll_url,
        })
    }

    async fn activate_on_web(&self) -> Result<String> {
        let response = self
            .client
            .get(&self.resources.sign_in_page)
            .query(&[
                ("pwsdid", self.user.device_id.as_str()),
                ("pwspid", DEFAULT_PLATFORM_ID),
                ("wsa", AFFILIATE),
                ("pwsav", APPLICATION_VERSION),
                ("pwsdm", DEFAULT_PLATFORM_ID),
                ("pwspos", DEVICE_OS),
                ("pwspov", DEVICE_OS_VERSION),
            ])
            .send()
            .await?
            .error_for_status()?;
        Ok(response.text().await?)
    }

    async fn get_qr_code(&self, qr_path: &str) -> Result<Bytes> {
        let url = Url::parse(&self.resources.sign_in_page)?.join(qr_path)?;
        let client = self.client.clone();
        let response = client.get(url).send().await?.error_for_status()?;
        Ok(response.bytes().await?)
    }
}

/// Waits for the user to activate the device. Returns `None` if they take too long.
pub async fn poll_activation(client: reqwest::Client, url: Url) -> Result<Option<UserInfo>> {
    let deadline = Instant::now() + SIGN_IN_TIMEOUT;
    let mut failures = 0;

    while Instant::now() < deadline {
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
            ("Complete", None) => return Err(Error::msg("Missing redirect url")),
            ("Pending", _) => (),
            _ => return Err(Error::msg(format!("Invalid Status: {}", response.status))),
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

fn parse_user_info(url: String) -> Result<UserInfo> {
    let url = Url::parse(&url)?;
    let pairs: HashMap<_, _> = url.query_pairs().collect();
    let email = pairs.get("email").ok_or(Error::msg("Url missing email"))?;
    let user_id = pairs
        .get("userId")
        .ok_or(Error::msg("Url missing user id"))?;
    let user_key = pairs
        .get("userKey")
        .ok_or(Error::msg("Url missing user key"))?;
    Ok(UserInfo {
        email: email.to_string(),
        user_key: user_key.to_string(),
        user_id: user_id.to_string(),
    })
}
