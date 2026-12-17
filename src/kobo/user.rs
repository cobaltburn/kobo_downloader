use base64::{Engine, engine::general_purpose};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::kobo::request::AuthPost;

pub const AFFILIATE: &str = "Kobo";
pub const APPLICATION_VERSION: &str = "4.38.23171";
pub const DEFAULT_PLATFORM_ID: &str = "00000000-0000-0000-0000-000000000373";
pub const DISPLAY_PROFILE: &str = "Android";
// pub const DEVICE_MODEL: &str = "Kobo Aura ONE";
pub const DEVICE_OS: &str = "3.0.35+";
pub const DEVICE_OS_VERSION: &str = "NA";
// pub const USER_AGENT: &str = "Mozilla/5.0 (Linux; U; Android 2.0; en-us;) AppleWebKit/538.1 (KHTML, like Gecko) Version/4.0 Mobile Safari/538.1 (Kobo Touch 0373/4.38.23171)";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub email: Option<String>,
    pub device_id: String,
    pub serial_number: String,
    pub user_id: Option<String>,
    pub user_key: Option<String>,
}

impl Default for User {
    fn default() -> Self {
        Self {
            email: None,
            device_id: generate_hex_digit_str(64),
            serial_number: generate_hex_digit_str(32),
            user_id: None,
            user_key: None,
        }
    }
}

impl User {
    pub fn update_user_info(&mut self, email: String, user_key: String, user_id: String) {
        self.email = Some(email);
        self.user_key = Some(user_key);
        self.user_id = Some(user_id);
    }

    pub fn auth_post(&self) -> AuthPost {
        let client_key = general_purpose::STANDARD.encode(DEFAULT_PLATFORM_ID);
        AuthPost {
            affiliate_name: AFFILIATE.to_string(),
            app_version: APPLICATION_VERSION.to_string(),
            device_id: self.device_id.to_string(),
            platform_id: DEFAULT_PLATFORM_ID.to_string(),
            serial_number: self.serial_number.to_string(),
            client_key,
            user_key: self.user_key.clone(),
        }
    }

    pub fn sha256_key(&self) -> Vec<u8> {
        let user_id = self.user_id.as_deref().unwrap_or_default();
        let mut hasher = Sha256::new();
        hasher.update(format!("{}{}", self.device_id, user_id));
        hasher.finalize()[16..].to_vec()
    }
}

pub fn generate_hex_digit_str(len: usize) -> String {
    let mut bytes = vec![0u8; len];
    rand::fill(&mut bytes);
    hex::encode(bytes)
}
