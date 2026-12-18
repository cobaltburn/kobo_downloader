use crate::kobo::{BookMetadata, Client};
use bytes::Bytes;
use gpui_kit::{AppContext as _, Context, Entity, Task, Window, component::select::SelectState};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug)]
pub struct Library {
    pub client: Entity<Client>,
    pub books: BTreeMap<String, Vec<BookMetadata>>,
    pub series_select: Entity<SelectState<Vec<String>>>,
    /// Downloads in progress, keyed by revision id. A book shows a spinner while it
    /// has an entry. Dropping the library (logging out) cancels them all.
    pub downloads: HashMap<String, Task<()>>,
    /// Held so that logging out, which drops the library, cancels the refresh
    /// instead of letting it fail against the logged out client.
    pub refresh_task: Option<Task<bool>>,
}

impl Library {
    pub fn new(client: Entity<Client>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let series_select =
            cx.new(|cx| SelectState::new(Vec::new(), None, window, cx).searchable(true));
        Self {
            client,
            series_select,
            refresh_task: None,
            books: BTreeMap::default(),
            downloads: HashMap::new(),
        }
    }

    pub fn set_book_cover(&mut self, id: String, bytes: Bytes) {
        if let Some(book) = self.books_mut().find(|e| e.cover_image_id == id) {
            book.set_cover_image(bytes);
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

    pub fn set_books(
        &mut self,
        books: BTreeMap<String, Vec<BookMetadata>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.books = books;
        let series: Vec<_> = self.books.keys().cloned().collect();
        self.series_select.update(cx, |this, cx| {
            this.set_items(series, window, cx);
        })
    }
}
