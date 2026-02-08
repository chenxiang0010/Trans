use gpui::*;

use crate::translator::{persist_selected_engine, translate_with_engine, TranslateEngine};

use super::{LanguagePicker, TranslatorView};

impl TranslatorView {
    pub(super) fn clear_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        self.output_text.clear();
        self.status_text = "已清空".to_string();
        self.translating = false;
        cx.notify();
    }

    pub(super) fn copy_output(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.output_text.trim().is_empty() {
            self.status_text = "没有可复制的译文".to_string();
            cx.notify();
            return;
        }

        cx.write_to_clipboard(ClipboardItem::new_string(self.output_text.clone()));
        self.status_text = "译文已复制".to_string();
        cx.notify();
    }

    pub(super) fn translate_input_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.translating {
            return;
        }

        let source = self.input.read(cx).value().to_string();
        let source = source.trim().to_string();

        if source.is_empty() {
            self.status_text = "请输入要翻译的文本".to_string();
            self.focus_input(window, cx);
            cx.notify();
            return;
        }

        self.request_seq += 1;
        let request_seq = self.request_seq;
        let from = self.source_lang.clone();
        let to = self.target_lang.clone();
        let engine = self.engine;

        self.translating = true;
        self.status_text = "翻译中...".to_string();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { translate_with_engine(&source, &from, &to, engine) })
                .await;

            let _ = this.update(cx, |view, cx| {
                if view.request_seq != request_seq {
                    return;
                }

                view.translating = false;
                match result {
                    Ok(text) => {
                        view.output_text = text;
                        view.status_text = "翻译完成".to_string();
                    }
                    Err(err) => {
                        view.status_text = format!("翻译失败: {err}");
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn swap_languages(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        std::mem::swap(&mut self.source_lang, &mut self.target_lang);
        if self.target_lang == "auto" {
            self.target_lang = "en".to_string();
        }

        self.language_picker = LanguagePicker::None;
        self.status_text = "已切换翻译方向".to_string();
        cx.notify();
    }

    pub(super) fn toggle_source_picker(
        &mut self,
        _: &ClickEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.language_picker = if self.language_picker == LanguagePicker::Source {
            LanguagePicker::None
        } else {
            LanguagePicker::Source
        };
        cx.notify();
    }

    pub(super) fn toggle_target_picker(
        &mut self,
        _: &ClickEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.language_picker = if self.language_picker == LanguagePicker::Target {
            LanguagePicker::None
        } else {
            LanguagePicker::Target
        };
        cx.notify();
    }

    pub(super) fn toggle_engine_picker(
        &mut self,
        _: &ClickEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.language_picker = if self.language_picker == LanguagePicker::Engine {
            LanguagePicker::None
        } else {
            LanguagePicker::Engine
        };
        cx.notify();
    }

    pub(super) fn set_source_language(&mut self, lang: &str, cx: &mut Context<Self>) {
        self.source_lang = lang.to_string();
        if self.source_lang == self.target_lang {
            self.target_lang = if self.source_lang == "zh" {
                "en".to_string()
            } else {
                "zh".to_string()
            };
        }

        self.language_picker = LanguagePicker::None;
        self.status_text = "已切换源语言".to_string();
        cx.notify();
    }

    pub(super) fn set_target_language(&mut self, lang: &str, cx: &mut Context<Self>) {
        self.target_lang = lang.to_string();
        if self.target_lang == "auto" {
            self.target_lang = "zh".to_string();
        }
        if self.source_lang == self.target_lang {
            self.source_lang = "auto".to_string();
        }

        self.language_picker = LanguagePicker::None;
        self.status_text = "已切换目标语言".to_string();
        cx.notify();
    }

    pub(super) fn set_engine(&mut self, engine: TranslateEngine, cx: &mut Context<Self>) {
        self.engine = engine;
        self.language_picker = LanguagePicker::None;
        self.status_text = match persist_selected_engine(self.engine) {
            Ok(()) => format!("已切换翻译引擎：{}", self.engine.code()),
            Err(err) => format!(
                "已切换翻译引擎：{}（保存失败：{}）",
                self.engine.code(),
                err
            ),
        };
        cx.notify();
    }

    pub(super) fn reset_engine_setting(
        &mut self,
        _: &ClickEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.engine = TranslateEngine::Caiyun;
        self.language_picker = LanguagePicker::None;
        self.status_text = match persist_selected_engine(self.engine) {
            Ok(()) => "已重置引擎设置为默认：caiyun".to_string(),
            Err(err) => format!("已恢复默认引擎（保存失败：{}）", err),
        };
        cx.notify();
    }
}
