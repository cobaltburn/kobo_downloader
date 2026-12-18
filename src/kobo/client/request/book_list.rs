use bytes::Bytes;
use gpui_kit::{ClickEvent, Context, Image, ImageFormat, IntoElement};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{screen::Library, widget::BookIcon};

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
    pub fn icon(&self, cx: &Context<Library>) -> impl IntoElement {
        let title = self.title.clone();
        let revision_id = self.revision_id.clone();
        BookIcon::new(self.title.as_str(), self.cover_image.clone()).on_click(cx.listener(
            move |this, _: &ClickEvent, window, cx| {
                this.download_epub(title.clone(), revision_id.clone(), window, cx)
            },
        ))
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
