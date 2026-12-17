use serde::{Deserialize, Serialize};

pub const KDRM: &str = "KDRM";
pub const ADOBE_DRM: &str = "AdobeDrm";
const DRM_TYPES: [&str; 2] = [KDRM, ADOBE_DRM];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ContentInfo {
    pub content_urls: Vec<ContentUrl>,
    pub content_keys: Vec<ContentKey>,
}

impl ContentInfo {
    pub fn content_url(&self) -> Option<&ContentUrl> {
        self.content_urls
            .iter()
            .find(|e| e.drm_type == KDRM || e.drm_type.is_empty())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ContentUrl {
    pub display_profile: String,
    #[serde(rename = "DRMType")]
    pub drm_type: String,
    pub download_url: String,
    pub url_format: String,
    pub byte_size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ContentKey {
    pub name: String,
    pub value: String,
}
