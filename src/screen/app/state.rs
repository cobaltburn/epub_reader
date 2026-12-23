use crate::screen::{Library, Screen};
use gpui_kit::{AppContext, Context, Entity};

#[derive(Debug)]
pub struct App {
    pub library: Entity<Library>,
    pub screen: Screen,
}

impl App {
    pub fn new(cx: &mut Context<Self>) -> Self {
        App {
            library: cx.new(|cx| Library::new(cx)),
            screen: Screen::default(),
        }
    }
}
