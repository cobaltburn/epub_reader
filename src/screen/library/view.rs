use crate::screen::Library;
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
    base::v_flex,
    component::button::{Button, ButtonVariants as _},
};

impl Render for Library {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .h_full()
            .child(
                Button::new("folder-select-button")
                    .label("folder")
                    .primary()
                    .on_click(cx.listener(Self::select_folder)),
            )
            .child(self.book_scrollable(cx))
    }
}
