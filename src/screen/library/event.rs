use crate::{
    book::{BookEvent, BookEventEmitter},
    screen::Library,
};
use gpui_kit::EventEmitter;

impl EventEmitter<BookEvent> for Library {}

impl BookEventEmitter for Library {}
