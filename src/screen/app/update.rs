use std::path::Path;

use gpui_kit::{AppContext, Context, Entity, Window};

use crate::{
    book::BookEvent,
    screen::{App, Library, Reader, Screen},
};

impl App {
    pub fn on_book_event(
        &mut self,
        _: &Entity<Library>,
        event: &BookEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            BookEvent::OpenBook(path) => self.open_book(path, cx),
        }
    }

    pub fn open_book(&mut self, path: impl AsRef<Path>, cx: &mut Context<Self>) {
        let path = path.as_ref().to_path_buf();
        cx.spawn(async move |this, cx| {
            let reader = cx
                .background_spawn(async move { Reader::open(path) })
                .await?;
            this.update(cx, |this, cx| {
                this.screen = Screen::Reader(cx.new(|_| reader));
                cx.notify();
            })?;
            Ok::<_, anyhow::Error>(())
        })
        .detach();
    }
}
