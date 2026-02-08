mod actions;
mod options;
mod render;
mod state;

use gpui::*;
use gpui_component::input::InputState;

use crate::translator::TranslateEngine;

pub struct TranslatorView {
    input: Entity<InputState>,
    output_text: String,
    status_text: String,
    translating: bool,
    request_seq: u64,
    source_lang: String,
    target_lang: String,
    engine: TranslateEngine,
    language_picker: LanguagePicker,
    input_value_last: String,
    input_value_prev: String,
    ignore_next_input_change: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LanguagePicker {
    None,
    Source,
    Target,
    Engine,
}
