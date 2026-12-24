use std::path::PathBuf;

use gpui_kit::{Context, EventEmitter};

#[derive(Debug, Clone)]
pub enum BookEvent {
    OpenBook(PathBuf),
}

pub trait BookEventEmitter: EventEmitter<BookEvent> + Sized {
    fn open_book(&self, path: impl Into<PathBuf>, cx: &mut Context<Self>) {
        cx.emit(BookEvent::OpenBook(path.into()));
        cx.notify();
    }
}
