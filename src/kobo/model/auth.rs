use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct AuthRefresh {
    pub app_version: String,
    pub client_key: String,
    pub platform_id: String,
    pub refresh_token: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct AuthPost {
    pub affiliate_name: String,
    pub app_version: String,
    pub client_key: String,
    pub device_id: String,
    pub platform_id: String,
    pub serial_number: String,
    pub user_key: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: String,
    pub refresh_token: String,
    pub user_key: Option<String>,
}
