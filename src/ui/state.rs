use gpui::*;
use gpui_component::input::{InputEvent, InputState, Position};

use crate::translator::load_persisted_engine;

use super::{LanguagePicker, TranslatorView};

impl TranslatorView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .rows(7)
                .placeholder("输入要翻译的文本")
        });

        let engine = load_persisted_engine();

        let view = Self {
            input,
            output_text: String::new(),
            status_text: "准备就绪".to_string(),
            translating: false,
            request_seq: 0,
            source_lang: "auto".to_string(),
            target_lang: "zh".to_string(),
            engine,
            language_picker: LanguagePicker::None,
            input_value_last: String::new(),
            input_value_prev: String::new(),
            ignore_next_input_change: false,
        };

        cx.subscribe_in(
            &view.input,
            window,
            |this, input, event, window, cx| match event {
                InputEvent::Change => {
                    if this.ignore_next_input_change {
                        this.ignore_next_input_change = false;
                        return;
                    }

                    let current_value = input.read(cx).value().to_string();
                    this.input_value_prev =
                        std::mem::replace(&mut this.input_value_last, current_value);
                }
                InputEvent::PressEnter { secondary } => {
                    if *secondary {
                        return;
                    }

                    if this.input_value_last != this.input_value_prev {
                        let restore_value = this.input_value_prev.clone();
                        let restore_pos = Self::text_end_position(&restore_value);
                        this.ignore_next_input_change = true;
                        input.update(cx, |input, cx| {
                            input.set_value(&restore_value, window, cx);
                            input.set_cursor_position(restore_pos, window, cx);
                        });
                        this.input_value_last = restore_value;
                    }

                    this.translate_input_text(window, cx);
                }
                _ => {}
            },
        )
        .detach();

        view.focus_input(window, cx);
        view
    }

    fn text_end_position(text: &str) -> Position {
        let mut line: u32 = 0;
        let mut character: u32 = 0;

        for ch in text.chars() {
            if ch == '\n' {
                line += 1;
                character = 0;
            } else {
                character += 1;
            }
        }

        Position::new(line, character)
    }

    pub fn focus_input(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| {
            input.focus(window, cx);
        });
    }

    pub(super) fn lang_picker_label(lang: &str) -> String {
        format!("{} ▾", Self::lang_label(lang))
    }

    pub(super) fn lang_label(lang: &str) -> &'static str {
        match lang {
            "auto" => "自动检测",
            "zh" => "简体中文",
            "zh-tw" => "中文（繁体）",
            "en" => "英文",
            "ar" => "阿拉伯语",
            "fr" => "法语",
            "de" => "德语",
            "el" => "希腊语",
            "id" => "印尼语",
            "it" => "意大利语",
            "ja" => "日语",
            "ko" => "韩语",
            "pl" => "波兰语",
            "pt" => "葡萄牙语",
            "ru" => "俄语",
            "es" => "西班牙语",
            "no" => "挪威语",
            "sw" => "斯瓦希里语",
            "th" => "泰语",
            "tr" => "土耳其语",
            "vi" => "越南语",
            "hi" => "印地语",
            _ => "未知",
        }
    }
}
