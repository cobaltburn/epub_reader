use gpui_kit::Entity;

mod app;
pub mod dialogs;
mod library;
mod reader;

pub use app::*;
pub use library::*;
pub use reader::*;

#[derive(Debug, Default)]
pub enum Screen {
    #[default]
    Library,
    Reader(Entity<Reader>),
}
