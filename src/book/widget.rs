use crate::book::{Book, BookEventEmitter};
use gpui_kit::{
    AnyElement, ClickEvent, Context, Image, IntoElement, ParentElement as _, Pixels, Size,
    Styled as _,
    base::v_flex,
    component::{button::Button, label::Label, skeleton::Skeleton},
    div, img,
};
use std::sync::Arc;

impl Book {
    pub fn book_icon<T: BookEventEmitter>(
        &self,
        size: Size<Pixels>,
        cx: &Context<T>,
    ) -> impl IntoElement {
        let path = self.path.clone();
        Button::new(format!("book-thumbnail-{}", self.title()))
            .w(size.width)
            .h(size.height)
            .py_2()
            .child(
                v_flex()
                    .size_full()
                    .gap_2()
                    .child(book_image(self.cover.clone()))
                    .child(
                        Label::new(self.title())
                            .h_10()
                            .w_full()
                            .text_center()
                            .text_ellipsis_middle(),
                    ),
            )
            .on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| this.open_book(path.clone(), cx)),
            )
    }
}

/// Fills the space left over by the title, the cover is scaled to fit inside it.
fn book_image(cover_image: Option<Arc<Image>>) -> impl IntoElement {
    div()
        .flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .relative()
        .items_center()
        .justify_center()
        .child(cover_image.map_or_else(image_skeleton, |source| {
            img(source).size_full().into_any_element()
        }))
}

fn image_skeleton() -> AnyElement {
    Skeleton::new().size_full().into_any_element()
}
