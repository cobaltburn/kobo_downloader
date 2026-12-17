use crate::{kobo::request::BookMetadata, screen::Library};
use bytes::Bytes;
use std::collections::BTreeMap;

impl Library {
    pub fn set_books(&mut self, books: BTreeMap<String, Vec<BookMetadata>>) {
        self.books = books;
    }

    pub fn set_book_cover(&mut self, id: String, bytes: Bytes) {
        if let Some(book) = self.books_mut().find(|e| e.cover_image_id == id) {
            book.set_cover_image(bytes);
        }
    }
}
