use crate::screen::Library;
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Styled as _,
    component::{VirtualList, scroll::ScrollableElement as _},
    div,
};

impl Library {
    pub fn book_scrollable(&self, cx: &Context<Self>) -> impl IntoElement {
        div()
            .gap_3()
            .flex()
            .flex_row()
            .flex_wrap()
            .size_full()
            .justify_center()
            .overflow_y_scrollbar()
            .children(self.book_icons(cx))
    }

    pub fn book_icons(&self, cx: &Context<Self>) -> impl Iterator<Item = impl IntoElement> {
        self.visible_books(cx)
            .map(|book| book.book_icon(250.0.into(), cx))
    }
}
