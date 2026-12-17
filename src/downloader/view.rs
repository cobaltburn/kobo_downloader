use crate::{downloader::Downloader, screen::Screen};
use gpui_kit::{
    ParentElement as _, Render, Styled, Window, div,
    prelude::{Context, IntoElement},
};

impl Render for Downloader {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().p_2().size_full().child(match self.screen.clone() {
            Screen::SignIn(entity) => entity.into_any_element(),
            Screen::Library(entity) => entity.into_any_element(),
            Screen::Landing => self.landing(cx),
        })
    }
}
