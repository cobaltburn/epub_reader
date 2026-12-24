use crate::screen::{Library, Screen};
use gpui_kit::{AppContext, Context, Entity, Window};

#[derive(Debug)]
pub struct App {
    pub library: Entity<Library>,
    pub screen: Screen,
}

impl App {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let library = cx.new(|cx| Library::new(cx));
        cx.subscribe_in(&library, window, Self::on_book_event)
            .detach();
        App {
            library,
            screen: Screen::default(),
        }
    }
}
