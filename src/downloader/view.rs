use crate::{downloader::Downloader, screen::Screen};
use gpui_kit::{
    ParentElement as _, Render, Styled, Window, div,
    prelude::{Context, IntoElement},
};

impl Render for Downloader {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().p_2().size_full().child(match &self.screen {
            Screen::SignIn(sign_in) => self.sign_in(sign_in, cx),
            Screen::Library(library) => library.clone().into_any_element(),
            Screen::Landing => self.landing(cx),
        })
    }
}
