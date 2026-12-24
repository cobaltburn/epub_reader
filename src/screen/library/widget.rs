use crate::screen::Library;
use gpui_kit::{
    Context, Div, IntoElement, ParentElement as _, Pixels, Size, Styled as _,
    base::h_flex,
    component::{scroll::ScrollableElement as _, v_virtual_list},
    container_query, div, px, size,
};
use std::{ops::Range, rc::Rc};

/// Every book is drawn at this size, the virtual list needs to know the row height up front.
const BOOK_SIZE: Size<Pixels> = size(px(250.), px(420.));
const BOOK_GAP: Pixels = px(12.);

impl Library {
    /// A virtualized grid of books: each list item is one row, and only the visible rows are built.
    pub fn book_scrollable(&self, cx: &Context<Self>) -> impl IntoElement {
        let library = cx.entity();
        let scroll_handle = self.scroll_handle.clone();
        let book_count = self.visible_books(cx).count();

        div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(container_query(move |available, _, _| {
                let columns = columns_in(available.width);
                let row_sizes = Rc::new(vec![BOOK_SIZE; book_count.div_ceil(columns)]);

                v_virtual_list(library, "book-rows", row_sizes, move |this, rows, _, cx| {
                    this.book_rows(rows, columns, cx)
                })
                .gap(BOOK_GAP)
                .track_scroll(&scroll_handle)
            }))
            .vertical_scrollbar(&self.scroll_handle)
    }

    fn book_rows(&self, rows: Range<usize>, columns: usize, cx: &Context<Self>) -> Vec<Div> {
        let mut icons = self
            .visible_books(cx)
            .skip(rows.start * columns)
            .map(|book| book.book_icon(BOOK_SIZE, cx));

        rows.map(|_| {
            h_flex()
                .w_full()
                .justify_center()
                .gap(BOOK_GAP)
                .children(icons.by_ref().take(columns))
        })
        .collect()
    }
}

/// How many books fit side by side in `width`, always at least one.
fn columns_in(width: Pixels) -> usize {
    (((width + BOOK_GAP) / (BOOK_SIZE.width + BOOK_GAP)) as usize).max(1)
}
