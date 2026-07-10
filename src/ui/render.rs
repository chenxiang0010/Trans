use gpui::*;
use gpui_component::{
    button::{Button, ButtonVariants as _},
    h_flex,
    input::Input,
    select::Select,
    v_flex, ActiveTheme as _, Icon, IconName, Sizable as _, TitleBar,
};

use super::{StatusKind, TranslatorView};

impl Render for TranslatorView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let background = theme.background;
        let foreground = theme.foreground;
        let primary = theme.primary;
        let muted_foreground = theme.muted_foreground;
        let status_color = match self.status_kind {
            StatusKind::Ready => theme.muted_foreground,
            StatusKind::Busy => theme.info,
            StatusKind::Ok => theme.success,
            StatusKind::Error => theme.danger,
        };

        v_flex()
            .size_full()
            .bg(background)
            .text_color(foreground)
            .key_context("Translator")
            .on_action(cx.listener(Self::on_translate_action))
            .on_action(cx.listener(Self::on_hide_action))
            .child(
                TitleBar::new().child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .text_color(primary)
                                .child(Icon::new(IconName::Globe).small()),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .child("Trans 翻译"),
                        ),
                ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h(px(0.))
                    .p_4()
                    .gap_3()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                Select::new(&self.source_select)
                                    .small()
                                    .w(px(150.))
                                    .menu_width(px(180.)),
                            )
                            .child(
                                Button::new("swap")
                                    .ghost()
                                    .small()
                                    .icon(IconName::Replace)
                                    .tooltip("交换语言方向")
                                    .on_click(cx.listener(Self::swap_languages)),
                            )
                            .child(
                                Select::new(&self.target_select)
                                    .small()
                                    .w(px(150.))
                                    .menu_width(px(180.)),
                            )
                            .child(div().flex_1())
                            .child(
                                Select::new(&self.engine_select)
                                    .small()
                                    .w(px(132.))
                                    .title_prefix("引擎：")
                                    .menu_width(px(132.)),
                            ),
                    )
                    .child(Input::new(&self.input).h(px(148.)))
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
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
                                    .outline()
                                    .icon(IconName::Copy)
                                    .label("复制译文")
                                    .on_click(cx.listener(Self::copy_output)),
                            )
                            .child(
                                Button::new("clear")
                                    .ghost()
                                    .icon(IconName::CircleX)
                                    .label("清空")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.clear_all(window, cx)
                                    })),
                            )
                            .child(div().flex_1())
                            .child(
                                Button::new("reset")
                                    .ghost()
                                    .icon(IconName::Undo2)
                                    .tooltip("恢复默认设置（引擎/语言）")
                                    .on_click(cx.listener(Self::reset_settings)),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h(px(0.))
                            .child(Input::new(&self.output).h_full()),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().size(px(7.)).rounded_full().bg(status_color))
                                    .child(
                                        div()
                                            .text_color(muted_foreground)
                                            .child(self.status_text.clone()),
                                    ),
                            )
                            .child(div().text_color(muted_foreground).child(
                                "Enter 翻译 · Ctrl+Enter 换行 · Esc 隐藏 · Ctrl+Alt+X 唤起 · Ctrl+Alt+Z 划词",
                            )),
                    ),
            )
    }
}
