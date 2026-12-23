use crate::screen::{App, Screen};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled as _, Window, div};

impl Render for App {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p_2().size_full().child(match &self.screen {
            Screen::Library => self.library.clone().into_any_element(),
            Screen::Reader(entity) => entity.clone().into_any_element(),
        })
    }
}
