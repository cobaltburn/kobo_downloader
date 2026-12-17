use gpui_kit::{
    App, ClickEvent, Image, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    Styled as _, Window,
    base::{Button, v_flex},
    component::{Sizable, label::Label, skeleton::Skeleton, spinner::Spinner},
    div, img,
    prelude::FluentBuilder,
    px,
};
use std::sync::Arc;

#[derive(IntoElement)]
pub struct BookIcon {
    pub title: SharedString,
    pub width: Pixels,
    pub cover_image: Option<Arc<Image>>,
    pub on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}

impl BookIcon {
    pub fn new(title: impl Into<SharedString>, cover_image: Option<Arc<Image>>) -> Self {
        Self {
            cover_image,
            title: title.into(),
            width: px(250.0),
            on_click: None,
        }
    }
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for BookIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new(format!("book-thumbnail-{}", self.title))
            .w(self.width)
            .child(
                v_flex()
                    .gap_2()
                    .child(div().flex().items_center().justify_center().child(
                        self.cover_image.map_or_else(
                            || Skeleton::new().min_h_80().into_any_element(),
                            |source| img(source).into_any_element(),
                        ),
                    ))
                    .child(
                        Label::new(self.title)
                            .h_10()
                            .w(self.width)
                            .text_center()
                            .text_ellipsis_middle(),
                    ),
            )
            .when_some(self.on_click, |b, handler| b.on_click(handler))
    }
}
