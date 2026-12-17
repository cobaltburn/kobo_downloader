use crate::screen::SignIn;
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window,
    base::{h_flex, v_flex},
    text,
};

impl Render for SignIn {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .gap_2()
            .items_center()
            .justify_center()
            .child(self.qr_code_image(cx))
            .child(text!(self.code.clone()))
    }
}
