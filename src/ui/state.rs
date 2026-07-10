use std::time::Duration;

use gpui::*;
use gpui_component::input::{InputEvent, InputState};
use gpui_component::select::{SelectEvent, SelectState};
use gpui_component::IndexPath;

use crate::translator::{load_settings, ENGINE_OPTIONS};

use super::options::{
    source_lang_items, target_lang_items, EngineItem, LangItem, SOURCE_LANG_OPTIONS,
    TARGET_LANG_OPTIONS,
};
use super::{StatusKind, TranslatorView};

const AUTO_TRANSLATE_DEBOUNCE: Duration = Duration::from_millis(600);

fn valid_lang(code: &str, options: &[(&'static str, &'static str)], fallback: &'static str) -> &'static str {
    options
        .iter()
        .find(|(candidate, _)| *candidate == code)
        .map(|(candidate, _)| *candidate)
        .unwrap_or(fallback)
}

pub(super) fn static_source_lang(code: &str) -> &'static str {
    valid_lang(code, &SOURCE_LANG_OPTIONS, "auto")
}

pub(super) fn static_target_lang(code: &str) -> &'static str {
    valid_lang(code, &TARGET_LANG_OPTIONS, "zh")
}

impl TranslatorView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = load_settings();
        let engine = settings.engine();
        let source_lang = static_source_lang(&settings.source_lang);
        let target_lang = static_target_lang(&settings.target_lang);

        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .rows(6)
                .placeholder("输入或粘贴要翻译的文本，停顿后自动翻译")
        });

        let output = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .placeholder("译文将显示在这里")
        });

        let source_index = SOURCE_LANG_OPTIONS
            .iter()
            .position(|(code, _)| *code == source_lang);
        let source_select = cx.new(|cx| {
            SelectState::new(
                source_lang_items(),
                source_index.map(IndexPath::new),
                window,
                cx,
            )
        });

        let target_index = TARGET_LANG_OPTIONS
            .iter()
            .position(|(code, _)| *code == target_lang);
        let target_select = cx.new(|cx| {
            SelectState::new(
                target_lang_items(),
                target_index.map(IndexPath::new),
                window,
                cx,
            )
        });

        let engine_index = ENGINE_OPTIONS.iter().position(|candidate| *candidate == engine);
        let engine_select = cx.new(|cx| {
            SelectState::new(
                ENGINE_OPTIONS.iter().copied().map(EngineItem).collect::<Vec<_>>(),
                engine_index.map(IndexPath::new),
                window,
                cx,
            )
        });

        cx.subscribe_in(&input, window, |this, _, event: &InputEvent, window, cx| {
            if let InputEvent::Change = event {
                if this.suppress_auto_translate {
                    this.suppress_auto_translate = false;
                    return;
                }
                this.schedule_auto_translate(window, cx);
            }
        })
        .detach();

        cx.subscribe_in(
            &source_select,
            window,
            |this, _, event: &SelectEvent<Vec<LangItem>>, window, cx| {
                let SelectEvent::Confirm(value) = event;
                if let Some(code) = value {
                    this.set_source_language(code, window, cx);
                }
            },
        )
        .detach();

        cx.subscribe_in(
            &target_select,
            window,
            |this, _, event: &SelectEvent<Vec<LangItem>>, window, cx| {
                let SelectEvent::Confirm(value) = event;
                if let Some(code) = value {
                    this.set_target_language(code, window, cx);
                }
            },
        )
        .detach();

        cx.subscribe_in(
            &engine_select,
            window,
            |this, _, event: &SelectEvent<Vec<EngineItem>>, window, cx| {
                let SelectEvent::Confirm(value) = event;
                if let Some(engine) = value {
                    this.set_engine(*engine, window, cx);
                }
            },
        )
        .detach();

        let view = Self {
            input,
            output,
            source_select,
            target_select,
            engine_select,
            status_kind: StatusKind::Ready,
            status_text: "准备就绪".to_string(),
            translating: false,
            request_seq: 0,
            debounce_seq: 0,
            last_request_key: None,
            source_lang: source_lang.to_string(),
            target_lang: target_lang.to_string(),
            engine,
            suppress_auto_translate: false,
        };

        view.focus_input(window, cx);
        view
    }

    pub fn focus_input(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| {
            input.focus(window, cx);
        });
    }

    pub(super) fn schedule_auto_translate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.debounce_seq += 1;

        let text = self.input.read(cx).value().to_string();
        if text.trim().is_empty() {
            // 输入被清空时同步清空译文，并作废未完成的请求
            self.request_seq += 1;
            self.translating = false;
            self.last_request_key = None;
            self.output.update(cx, |output, cx| output.set_value("", window, cx));
            self.set_status(StatusKind::Ready, "准备就绪", cx);
            return;
        }

        let seq = self.debounce_seq;
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(AUTO_TRANSLATE_DEBOUNCE).await;

            let _ = this.update_in(cx, |view, window, cx| {
                if view.debounce_seq == seq {
                    view.translate_input_text(window, cx);
                }
            });
        })
        .detach();
    }
}
