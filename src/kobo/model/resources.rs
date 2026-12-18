use crate::kobo::constants::{AUTH, REFRESH, STORE_API};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KoboConfigurationResponse {
    #[serde(rename = "Resources")]
    pub resources: Resources,
}

impl From<KoboConfigurationResponse> for Resources {
    fn from(response: KoboConfigurationResponse) -> Self {
        response.resources
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resources {
    pub get_download_link: String,
    pub get_download_keys: String,
    pub image_url_template: String,
    pub library_sync: String,
    pub library_search: String,
    pub library_items: String,
    pub device_auth: String,
    pub device_refresh: String,
    pub sign_in_page: String,
    pub content_access_book: String,
    pub remaining_book_series: String,
    pub book: String,
    pub library_book: String,
    pub productsv2: String,
    pub related_items: String,
}

impl Resources {
    pub fn image_url(&self, id: impl AsRef<str>) -> String {
        self.image_url_template
            .replace("{ImageId}", id.as_ref())
            .replace("{Width}", "250")
            .replace("{Height}", "0")
    }

    pub fn content_access_book(&self, product_id: &str) -> String {
        self.content_access_book.replace("{ProductId}", product_id)
    }
}

impl Default for Resources {
    fn default() -> Self {
        Self {
            device_auth: STORE_API.join(AUTH).unwrap().to_string(),
            device_refresh: STORE_API.join(REFRESH).unwrap().to_string(),
            get_download_link: Default::default(),
            get_download_keys: Default::default(),
            image_url_template: Default::default(),
            library_sync: Default::default(),
            library_search: Default::default(),
            library_items: Default::default(),
            sign_in_page: Default::default(),
            content_access_book: Default::default(),
            remaining_book_series: Default::default(),
            book: Default::default(),
            library_book: Default::default(),
            productsv2: Default::default(),
            related_items: Default::default(),
        }
    }
}
