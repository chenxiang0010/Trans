mod actions;
mod options;
mod render;
mod state;

use gpui::*;
use gpui_component::input::InputState;
use gpui_component::select::SelectState;

use crate::translator::TranslateEngine;

use options::{EngineItem, LangItem};

actions!(trans, [TranslateNow, HideTranslator]);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Ready,
    Busy,
    Ok,
    Error,
}

pub struct TranslatorView {
    input: Entity<InputState>,
    output: Entity<InputState>,
    source_select: Entity<SelectState<Vec<LangItem>>>,
    target_select: Entity<SelectState<Vec<LangItem>>>,
    engine_select: Entity<SelectState<Vec<EngineItem>>>,
    status_kind: StatusKind,
    status_text: String,
    translating: bool,
    request_seq: u64,
    debounce_seq: u64,
    // 最近一次已提交请求的去重键，避免防抖与手动 Enter 重复翻译同一内容
    last_request_key: Option<String>,
    source_lang: String,
    target_lang: String,
    engine: TranslateEngine,
    // 通过代码写入输入框时置位，跳过一次自动翻译调度
    suppress_auto_translate: bool,
}
