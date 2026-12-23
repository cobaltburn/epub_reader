use crate::screen::Reader;
use gpui_kit::{Context, IntoElement, Render, Styled as _, Window, base::v_flex};

impl Render for Reader {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex().h_full()
    }
}
