use crate::screen::Library;
use gpui_kit::{
    ParentElement as _, Render, Styled, Window,
    base::v_flex,
    prelude::{Context, IntoElement},
};

impl Render for Library {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .h_full()
            .child(self.top_bar(cx))
            .child(self.book_scrollable(cx))
    }
}
