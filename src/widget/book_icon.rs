use gpui_kit::{
    AnyElement, App, ClickEvent, Image, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, Styled as _, Window,
    base::{Button, v_flex},
    component::{Sizable, label::Label, skeleton::Skeleton, spinner::Spinner},
    div, img,
    prelude::FluentBuilder,
    px,
};
use std::sync::Arc;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct BookIcon {
    pub width: Pixels,
    pub title: SharedString,
    pub active: bool,
    pub cover_image: Option<Arc<Image>>,
    pub on_click: Option<ClickHandler>,
}

impl BookIcon {
    pub fn new(
        title: impl Into<SharedString>,
        cover_image: Option<Arc<Image>>,
        active: bool,
    ) -> Self {
        Self {
            cover_image,
            active,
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
                    .child(book_image(self.cover_image, self.active))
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

fn book_image(cover_image: Option<Arc<Image>>, active: bool) -> impl IntoElement {
    div()
        .flex()
        .relative()
        .items_center()
        .justify_center()
        .child(cover_image.map_or_else(image_skeleton, |source| img(source).into_any_element()))
        .when(active, |e| e.child(center_spinner()))
}

fn image_skeleton() -> AnyElement {
    Skeleton::new().min_h_80().into_any_element()
}

fn center_spinner() -> impl IntoElement {
    div()
        .flex()
        .inset_0()
        .absolute()
        .items_center()
        .justify_center()
        .child(Spinner::new().with_size(px(128.0)))
}
