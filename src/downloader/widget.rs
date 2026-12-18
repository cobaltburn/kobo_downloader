use crate::{downloader::Downloader, screen::SignIn};
use gpui_kit::{
    AnyElement, Context, IntoElement, ParentElement, Styled,
    assets::IconName,
    base::v_flex,
    component::{
        button::{Button, ButtonVariants as _},
        empty::{Empty, EmptyContent},
    },
    img, text,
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
                .loading(!self.can_sign_in(cx))
                .on_click(cx.listener(Self::start_sign_in))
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

    pub fn sign_in(&self, sign_in: &SignIn, cx: &Context<Self>) -> AnyElement {
        v_flex()
            .size_full()
            .gap_2()
            .items_center()
            .justify_center()
            .child(img(sign_in.qr_code.clone()).max_size_128())
            .child(text!(sign_in.code.clone()))
            .child(
                Button::new("sign-in-refresh-button")
                    .primary()
                    .loading(!self.can_sign_in(cx))
                    .child(IconName::RefreshCw)
                    .on_click(cx.listener(Self::start_sign_in)),
            )
            .into_any_element()
    }
}
