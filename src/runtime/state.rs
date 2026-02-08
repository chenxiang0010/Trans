use gpui::*;
use crate::ui::TranslatorView;

#[derive(Default)]
pub struct RuntimeState {
    pub window: Option<AnyWindowHandle>,
    pub view: Option<WeakEntity<TranslatorView>>,
}

impl Global for RuntimeState {}
