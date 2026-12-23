use crate::book::Book;
use gpui_kit::{
    AnyElement, Context, Image, IntoElement, ParentElement as _, Pixels, Styled as _,
    base::v_flex,
    component::{button::Button, label::Label, skeleton::Skeleton},
    div, img,
};
use std::sync::Arc;

impl Book {
    pub fn book_icon<T>(&self, width: Pixels, cx: &Context<T>) -> impl IntoElement {
        Button::new(format!("book-thumbnail-{}", self.title()))
            .w(width)
            .child(
                v_flex()
                    .gap_2()
                    .child(book_image(self.cover.clone()))
                    .child(
                        Label::new(self.title())
                            .h_10()
                            .w(width)
                            .text_center()
                            .text_ellipsis_middle(),
                    ),
            )
        // .when_some(self.on_click, |b, handler| b.on_click(handler))
    }
}

fn book_image(cover_image: Option<Arc<Image>>) -> impl IntoElement {
    div()
        .flex()
        .relative()
        .items_center()
        .justify_center()
        .child(cover_image.map_or_else(image_skeleton, |source| img(source).into_any_element()))
}

fn image_skeleton() -> AnyElement {
    Skeleton::new().min_h_80().into_any_element()
}
