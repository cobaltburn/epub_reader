use crate::book::Book;
use gpui_kit::{Context, base::VirtualListScrollHandle};

pub struct Library {
    pub books: Vec<Book>,
    pub scroll_handle: VirtualListScrollHandle,
}

impl Library {
    pub fn new(_: &mut Context<Self>) -> Self {
        Library {
            books: Vec::new(),
            scroll_handle: VirtualListScrollHandle::new(),
        }
    }

    pub fn visible_books(&self, cx: &Context<Self>) -> impl Iterator<Item = &Book> {
        self.books.iter()
    }
}
