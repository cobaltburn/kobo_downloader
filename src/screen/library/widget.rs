use crate::{kobo::request::BookMetadata, screen::Library, widget::BookIcon};
use gpui_kit::{
    ClickEvent, Context, IntoElement, ParentElement as _, Styled as _,
    assets::IconName,
    base::h_flex,
    component::{
        button::{Button, ButtonVariants as _},
        scroll::ScrollableElement as _,
        select::Select,
    },
    div,
};

impl Library {
    pub fn top_bar(&self, cx: &Context<Self>) -> impl IntoElement {
        h_flex()
            .p_2()
            .gap_2()
            .w_full()
            .child(
                Button::new("logout-button")
                    .primary()
                    .label("logout")
                    .on_click(cx.listener(Self::logout)),
            )
            .child(Select::new(&self.series_select))
            .child(
                Button::new("refresh-button")
                    .primary()
                    .child(IconName::RefreshCw)
                    .on_click(cx.listener(Self::refresh_library)),
            )
    }

    pub fn book_scrollable(&self, cx: &Context<Self>) -> impl IntoElement {
        div()
            .gap_3()
            .flex()
            .flex_row()
            .flex_wrap()
            .size_full()
            .justify_center()
            .overflow_y_scrollbar()
            .children(self.book_icons(cx))
    }

    pub fn book_icons(&self, cx: &Context<Self>) -> impl Iterator<Item = impl IntoElement> {
        self.visible_books(cx).map(|book| self.book_icon(book, cx))
    }

    pub fn book_icon(&self, book: &BookMetadata, cx: &Context<Self>) -> impl IntoElement {
        let isbn = book.isbn.clone();
        let title = book.title.clone();
        let revision_id = book.revision_id.clone();
        let active = self.active_downloads.contains(&isbn);

        BookIcon::new(book.title.as_str(), book.cover_image.clone(), active).on_click(cx.listener(
            move |this, _: &ClickEvent, window, cx| {
                this.download_epub(isbn.clone(), title.clone(), revision_id.clone(), window, cx)
            },
        ))
    }
}
