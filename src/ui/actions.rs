use std::time::Instant;

use gpui::*;

use crate::translator::{
    translate_with_fallback, update_settings, TranslateEngine, DEFAULT_SOURCE_LANG,
    DEFAULT_TARGET_LANG,
};

use super::options::lang_label;
use super::state::{static_source_lang, static_target_lang};
use super::{HideTranslator, StatusKind, TranslateNow, TranslatorView};

impl TranslatorView {
    pub(super) fn set_status(
        &mut self,
        kind: StatusKind,
        text: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        self.status_kind = kind;
        self.status_text = text.into();
        cx.notify();
    }

    fn persist_current_settings(&self) -> Result<(), String> {
        let engine = self.engine.code().to_string();
        let source_lang = self.source_lang.clone();
        let target_lang = self.target_lang.clone();
        update_settings(move |settings| {
            settings.engine = engine;
            settings.source_lang = source_lang;
            settings.target_lang = target_lang;
        })
    }

    fn persist_and_status(&mut self, message: String, cx: &mut Context<Self>) {
        match self.persist_current_settings() {
            Ok(()) => self.set_status(StatusKind::Ok, message, cx),
            Err(err) => self.set_status(
                StatusKind::Error,
                format!("{message}（保存设置失败：{err}）"),
                cx,
            ),
        }
    }

    fn sync_selects(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let source_code = static_source_lang(&self.source_lang);
        let target_code = static_target_lang(&self.target_lang);
        let engine = self.engine;

        self.source_select.update(cx, |select, cx| {
            select.set_selected_value(&source_code, window, cx)
        });
        self.target_select.update(cx, |select, cx| {
            select.set_selected_value(&target_code, window, cx)
        });
        self.engine_select.update(cx, |select, cx| {
            select.set_selected_value(&engine, window, cx)
        });
    }

    fn retranslate_if_has_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.input.read(cx).value().trim().is_empty() {
            self.translate_input_text(window, cx);
        }
    }

    pub(super) fn on_translate_action(
        &mut self,
        _: &TranslateNow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.translate_input_text(window, cx);
    }

    pub(super) fn on_hide_action(
        &mut self,
        _: &HideTranslator,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        crate::runtime::hide_translator_window(window);
    }

    pub(super) fn clear_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.debounce_seq += 1;
        self.request_seq += 1;
        self.translating = false;
        self.last_request_key = None;
        self.suppress_auto_translate = true;
        self.input.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        self.output
            .update(cx, |output, cx| output.set_value("", window, cx));
        self.set_status(StatusKind::Ready, "已清空", cx);
    }

    pub(super) fn copy_output(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        let text = self.output.read(cx).value().to_string();
        if text.trim().is_empty() {
            self.set_status(StatusKind::Error, "没有可复制的译文", cx);
            return;
        }

        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.set_status(StatusKind::Ok, "译文已复制", cx);
    }

    pub(super) fn translate_input_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let source = self.input.read(cx).value().trim().to_string();
        if source.is_empty() {
            self.set_status(StatusKind::Ready, "请输入要翻译的文本", cx);
            self.focus_input(window, cx);
            return;
        }

        let request_key = format!(
            "{}|{}|{}|{}",
            self.engine.code(),
            self.source_lang,
            self.target_lang,
            source
        );
        if self.last_request_key.as_deref() == Some(request_key.as_str()) {
            return;
        }
        self.last_request_key = Some(request_key);

        self.debounce_seq += 1;
        self.request_seq += 1;
        let request_seq = self.request_seq;
        let from = self.source_lang.clone();
        let to = self.target_lang.clone();
        let engine = self.engine;

        self.translating = true;
        self.set_status(StatusKind::Busy, format!("翻译中 · {}", engine.label()), cx);

        cx.spawn_in(window, async move |this, cx| {
            let started = Instant::now();
            let result = cx
                .background_executor()
                .spawn(async move { translate_with_fallback(&source, &from, &to, engine) })
                .await;
            let elapsed = format!("{:.1}s", started.elapsed().as_secs_f32());

            let _ = this.update_in(cx, |view, window, cx| {
                if view.request_seq != request_seq {
                    return;
                }

                view.translating = false;
                match result {
                    Ok(outcome) => {
                        view.output.update(cx, |output, cx| {
                            output.set_value(&outcome.text, window, cx)
                        });
                        let message = if outcome.fell_back {
                            format!(
                                "翻译完成 · {}（{} 不可用，已自动切换）· {elapsed}",
                                outcome.engine.label(),
                                engine.label()
                            )
                        } else {
                            format!("翻译完成 · {} · {elapsed}", outcome.engine.label())
                        };
                        view.set_status(StatusKind::Ok, message, cx);
                    }
                    Err(err) => {
                        view.last_request_key = None;
                        let brief = err.lines().next().unwrap_or("未知错误").to_string();
                        view.set_status(StatusKind::Error, format!("翻译失败：{brief}"), cx);
                    }
                }
            });
        })
        .detach();
    }

    pub(super) fn swap_languages(
        &mut self,
        _: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        std::mem::swap(&mut self.source_lang, &mut self.target_lang);
        if self.target_lang == "auto" {
            self.target_lang = if self.source_lang == "en" {
                "zh".to_string()
            } else {
                "en".to_string()
            };
        }
        if self.target_lang == self.source_lang {
            self.target_lang = if self.source_lang == "zh" {
                "en".to_string()
            } else {
                "zh".to_string()
            };
        }

        self.sync_selects(window, cx);
        self.persist_and_status("已交换语言方向".to_string(), cx);
        self.retranslate_if_has_input(window, cx);
    }

    pub(super) fn set_source_language(
        &mut self,
        code: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.source_lang == code {
            return;
        }

        self.source_lang = code.to_string();
        if self.source_lang == self.target_lang {
            self.target_lang = if code == "zh" {
                "en".to_string()
            } else {
                "zh".to_string()
            };
        }

        self.sync_selects(window, cx);
        self.persist_and_status(format!("源语言：{}", lang_label(code)), cx);
        self.retranslate_if_has_input(window, cx);
    }

    pub(super) fn set_target_language(
        &mut self,
        code: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.target_lang == code {
            return;
        }

        self.target_lang = code.to_string();
        if self.source_lang == self.target_lang {
            self.source_lang = "auto".to_string();
        }

        self.sync_selects(window, cx);
        self.persist_and_status(format!("目标语言：{}", lang_label(code)), cx);
        self.retranslate_if_has_input(window, cx);
    }

    pub(super) fn set_engine(
        &mut self,
        engine: TranslateEngine,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.engine == engine {
            return;
        }

        self.engine = engine;
        self.sync_selects(window, cx);
        self.persist_and_status(format!("翻译引擎：{}", engine.label()), cx);
        self.retranslate_if_has_input(window, cx);
    }

    pub(super) fn reset_settings(
        &mut self,
        _: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.engine = TranslateEngine::Caiyun;
        self.source_lang = DEFAULT_SOURCE_LANG.to_string();
        self.target_lang = DEFAULT_TARGET_LANG.to_string();
        self.sync_selects(window, cx);
        self.persist_and_status("已恢复默认设置".to_string(), cx);
    }

    /// 划词翻译入口：写入取到的文本并立即翻译。
    pub fn set_source_text_and_translate(
        &mut self,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.suppress_auto_translate = true;
        self.input.update(cx, |input, cx| {
            input.set_value(text, window, cx);
            input.focus(window, cx);
        });
        self.translate_input_text(window, cx);
    }
}
