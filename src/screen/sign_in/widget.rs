use gpui_kit::{Context, IntoElement, Styled, img};

use crate::screen::SignIn;

impl SignIn {
    pub fn qr_code_image(&self, _: &Context<Self>) -> impl IntoElement {
        img(self.qr_code.clone()).max_size_128()
    }
}
