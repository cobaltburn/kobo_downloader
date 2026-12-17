use crate::{
    error::Result,
    kobo::{
        request::AuthRefresh,
        user::{APPLICATION_VERSION, DEFAULT_PLATFORM_ID},
    },
};
use base64::{Engine as _, engine::general_purpose};
use reqwest::header::HeaderValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    pub access_token: String,
    pub refresh_token: String,
}

impl Token {
    pub fn new(access_token: String, refresh_token: String) -> Self {
        Self {
            access_token,
            refresh_token,
        }
    }

    pub fn refresh_post(&self) -> AuthRefresh {
        let client_key = general_purpose::STANDARD.encode(DEFAULT_PLATFORM_ID);
        AuthRefresh {
            app_version: APPLICATION_VERSION.to_string(),
            client_key,
            platform_id: DEFAULT_PLATFORM_ID.to_string(),
            refresh_token: self.refresh_token.clone(),
        }
    }

    pub fn bearer_token(&self) -> Result<HeaderValue> {
        let token = HeaderValue::from_str(&format!("Bearer {}", self.access_token))?;
        Ok(token)
    }
}
