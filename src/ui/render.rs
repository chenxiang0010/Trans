use gpui::*;
use gpui_component::{
    button::{Button, ButtonVariants as _},
    input::Input,
};

use crate::translator::ENGINE_OPTIONS;

use super::options::{SOURCE_LANG_OPTIONS, TARGET_LANG_OPTIONS};
use super::{LanguagePicker, TranslatorView};

impl TranslatorView {
    fn render_lang_picker(&self, cx: &mut Context<Self>) -> Div {
        if self.language_picker == LanguagePicker::Engine {
            return self.render_engine_picker(cx);
        }

        let is_source = self.language_picker == LanguagePicker::Source;
        let options = if is_source {
            &SOURCE_LANG_OPTIONS[..]
        } else {
            &TARGET_LANG_OPTIONS[..]
        };

        div()
            .bg(rgb(0xffffff))
            .rounded_sm()
            .border_1()
            .border_color(rgb(0xd1d5db))
            .p_2()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(options.iter().enumerate().map(|(idx, (code, label))| {
                let is_selected = if is_source {
                    self.source_lang == *code
                } else {
                    self.target_lang == *code
                };

                if is_source {
                    let code = code.to_string();
                    let mut button = Button::new(("source-lang", idx)).label(*label);
                    if is_selected {
                        button = button.primary();
                    }

                    button
                        .on_click(cx.listener(move |this, _, _, cx| this.set_source_language(&code, cx)))
                } else {
                    let code = code.to_string();
                    let mut button = Button::new(("target-lang", idx)).label(*label);
                    if is_selected {
                        button = button.primary();
                    }

                    button
                        .on_click(cx.listener(move |this, _, _, cx| this.set_target_language(&code, cx)))
                }
            }))
    }

    fn render_engine_picker(&self, cx: &mut Context<Self>) -> Div {
        div()
            .bg(rgb(0xffffff))
            .rounded_sm()
            .border_1()
            .border_color(rgb(0xd1d5db))
            .p_2()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(ENGINE_OPTIONS.iter().enumerate().map(|(idx, engine)| {
                let is_selected = self.engine == *engine;
                let mut button = Button::new(("engine", idx)).label(engine.option_label());
                if is_selected {
                    button = button.primary();
                }

                let engine = *engine;
                button.on_click(cx.listener(move |this, _, _, cx| this.set_engine(engine, cx)))
            }))
    }
}

impl Render for TranslatorView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let output = if self.output_text.trim().is_empty() {
            "译文会显示在这里".to_string()
        } else {
            self.output_text.clone()
        };

        let mut layout = div()
            .size_full()
            .bg(rgb(0xf3f4f6))
            .p_4()
            .gap_3()
            .flex()
            .flex_col()
            .child(Input::new(&self.input).h(px(180.0)))
            .child(
                div()
                    .bg(rgb(0xe5e7eb))
                    .rounded_sm()
                    .px_2()
                    .py_2()
                    .text_sm()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        Button::new("source_lang")
                            .label(Self::lang_picker_label(&self.source_lang))
                            .on_click(cx.listener(Self::toggle_source_picker)),
                    )
                    .child(
                        Button::new("swap_lang")
                            .label("⇄")
                            .on_click(cx.listener(Self::swap_languages)),
                    )
                    .child(
                        Button::new("target_lang")
                            .label(Self::lang_picker_label(&self.target_lang))
                            .on_click(cx.listener(Self::toggle_target_picker)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("reset_engine_setting")
                            .label("重置设置")
                            .on_click(cx.listener(Self::reset_engine_setting)),
                    )
                    .child(
                        Button::new("engine_picker")
                            .label(self.engine.picker_label())
                            .on_click(cx.listener(Self::toggle_engine_picker)),
                    ),
            );

        if self.language_picker != LanguagePicker::None {
            layout = layout.child(self.render_lang_picker(cx));
        }

        layout
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("translate")
                            .primary()
                            .label("翻译")
                            .loading(self.translating)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.translate_input_text(window, cx)
                            })),
                    )
                    .child(
                        Button::new("copy")
                            .label("复制译文")
                            .on_click(cx.listener(Self::copy_output)),
                    )
                    .child(
                        Button::new("clear")
                            .label("清空")
                            .on_click(cx.listener(|this, _, window, cx| this.clear_all(window, cx))),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .bg(rgb(0xffffff))
                    .rounded_sm()
                    .border_1()
                    .border_color(rgb(0xd1d5db))
                    .p_3()
                    .child(output),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0x6b7280))
                    .child("Enter 翻译，Ctrl+Enter 换行"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x4b5563))
                    .child(self.status_text.clone()),
            )
    }
}
