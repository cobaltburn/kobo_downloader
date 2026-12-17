use crate::{
    downloader::{Downloader, InitStep},
    kobo::request::BookMetadata,
};
use gpui_kit::{AppContext as _, Context, Entity, Window, component::select::SelectState};
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Library {
    pub books: BTreeMap<String, Vec<BookMetadata>>,
    pub series_select: Entity<SelectState<Vec<String>>>,
}

impl Library {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let series_select =
            cx.new(|cx| SelectState::new(Vec::new(), None, window, cx).searchable(true));
        Self {
            series_select,
            books: BTreeMap::default(),
        }
    }

    pub fn visible_books(&self, cx: &Context<Self>) -> impl Iterator<Item = &BookMetadata> {
        let selected = self.series_select.read(cx).selected_value();
        self.books
            .iter()
            .filter(move |(series, _)| selected.is_none_or(|s| s == series.as_str()))
            .flat_map(|(_, books)| books)
    }

    pub fn books(&self) -> impl Iterator<Item = &BookMetadata> {
        self.books.values().flatten()
    }

    pub fn cover_ids(&self) -> impl Iterator<Item = &str> {
        self.books().map(|e| e.cover_image_id.as_str())
    }

    pub fn books_mut(&mut self) -> impl Iterator<Item = &mut BookMetadata> {
        self.books.values_mut().flatten()
    }

    pub fn book_covers_ids(&self) -> impl Iterator<Item = &str> {
        self.books().map(|e| e.cover_image_id.as_str())
    }
}
