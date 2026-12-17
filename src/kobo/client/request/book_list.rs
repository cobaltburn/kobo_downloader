use bytes::Bytes;
use gpui_kit::{App, ClickEvent, Image, ImageFormat, IntoElement, Window};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::widget::BookIcon;

/// A single element of the top-level JSON array.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct LibrarySyncEntry {
    pub new_entitlement: Option<NewEntitlement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct NewEntitlement {
    pub book_entitlement: BookEntitlement,
    pub book_metadata: BookMetadata,
}

// ---------------------------------------------------------------------
// BookEntitlement
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BookEntitlement {
    pub accessibility: String,
}

// ---------------------------------------------------------------------
// BookMetadata
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BookMetadata {
    pub cross_revision_id: String,
    pub revision_id: String,
    #[serde(default)]
    pub active_revision_id: Option<String>,
    pub publisher: Publisher,
    pub publication_date: String,
    pub language: String,
    pub isbn: String,
    pub cover_image_id: String,
    pub cover_image_url: String,
    pub title: String,
    pub series: Series,
    pub locale: Locale,
    pub phonetic_pronunciations: PhoneticPronunciations,
    #[serde(skip)]
    pub cover_image: Option<Arc<Image>>,
}

impl BookMetadata {
    pub fn icon(
        &self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        BookIcon::new(self.title.as_str(), self.cover_image.clone()).on_click(on_click)
    }

    pub fn set_cover_image(&mut self, bytes: Bytes) {
        self.cover_image = Some(Arc::new(Image::from_bytes(
            ImageFormat::Jpeg,
            bytes.to_vec(),
        )))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Publisher {
    pub name: String,
    pub imprint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Series {
    pub id: String,
    pub name: String,
    pub number: String,
    pub number_float: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Locale {
    pub country_code: String,
    pub language_code: String,
    pub script_code: String,
}

/// Note: unlike the rest of `BookMetadata`, these keys are camelCase in the
/// source JSON, not PascalCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneticPronunciations {
    pub attribution_kana: String,
    pub publisher_kana: String,
    pub series_kana: String,
    pub title_kana: String,
}
