use crate::downloader::Downloader;
use gpui_kit::{
    AnyElement, Context, IntoElement, ParentElement, Styled,
    component::{
        button::Button,
        empty::{Empty, EmptyContent},
    },
};

impl Downloader {
    pub fn landing(&self, cx: &Context<Self>) -> AnyElement {
        let button = if self.startup_failed {
            Button::new("retry-button")
                .label("retry")
                .on_click(cx.listener(Self::retry_start))
        } else {
            Button::new("login-button")
                .label("login")
                .loading(!self.can_sign_in())
                .on_click(cx.listener(Self::active_on_web))
        };

        Empty::new()
            .size_full()
            .content(
                EmptyContent::new()
                    .justify_center()
                    .items_center()
                    .child(button),
            )
            .into_any_element()
    }
}
