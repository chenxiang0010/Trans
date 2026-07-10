use std::time::Duration;

use gpui::*;
use gpui_component::input::Enter;

use crate::runtime::capture::capture_selection_and_translate;
use crate::runtime::hotkey::{register_hotkeys, HotkeyState};
use crate::runtime::mouse_hook::{self, MouseHookEvent};
use crate::runtime::select_icon;
use crate::runtime::single_instance::take_show_window_request;
use crate::runtime::state::RuntimeState;
use crate::runtime::tray::{build_tray_icon, TrayState};
use crate::runtime::window::{open_or_focus_input_window, toggle_input_window};
use crate::translator::{load_settings, update_settings};
use crate::ui::{HideTranslator, TranslateNow};

#[cfg(target_os = "windows")]
use global_hotkey::{GlobalHotKeyEvent, HotKeyState as GlobalHotKeyState};
#[cfg(target_os = "windows")]
use tray_icon::menu::MenuEvent;

/// 划词图标无操作时自动隐藏的时长
#[cfg(target_os = "windows")]
const SELECT_ICON_TIMEOUT: Duration = Duration::from_secs(3);

#[cfg(target_os = "windows")]
pub fn run_app() {
    let app = Application::new().with_assets(gpui_component_assets::Assets);

    app.run(|cx: &mut App| {
        gpui_component::init(cx);
        cx.bind_keys([
            // Ctrl+Enter 换行（复用输入组件的换行动作）
            KeyBinding::new("ctrl-enter", Enter { secondary: true }, Some("Input")),
            // Enter 直接翻译：覆盖输入组件默认的“插入换行”，不再需要回滚文本
            KeyBinding::new("enter", TranslateNow, Some("Input")),
            KeyBinding::new("enter", TranslateNow, Some("Translator")),
            // Esc 隐藏窗口
            KeyBinding::new("escape", HideTranslator, Some("Input")),
            KeyBinding::new("escape", HideTranslator, Some("Translator")),
        ]);
        cx.set_global(RuntimeState::default());
        let _window_close_sub = cx.on_window_closed(|cx| {
            cx.update_global(|state: &mut RuntimeState, _| {
                state.window = None;
                state.view = None;
            });
        });

        let settings = load_settings();

        let tray = match build_tray_icon(settings.select_icon_enabled) {
            Ok(value) => value,
            Err(err) => {
                eprintln!("{err}");
                return;
            }
        };

        let (hotkey_manager, hotkeys) = match register_hotkeys() {
            Ok(value) => value,
            Err(err) => {
                eprintln!("{err}");
                return;
            }
        };

        cx.set_global(TrayState { _icon: tray.icon });
        cx.set_global(HotkeyState {
            _manager: hotkey_manager,
        });

        // 划词翻译：鼠标钩子 + 悬浮图标窗口
        mouse_hook::set_select_icon_enabled(settings.select_icon_enabled);
        mouse_hook::start_mouse_hook();
        select_icon::start_icon_window();

        let open_id = tray.open_id;
        let quit_id = tray.quit_id;
        let select_icon_item = tray.select_icon_item;

        cx.spawn(async move |cx| loop {
            while let Ok(event) = MenuEvent::receiver().try_recv() {
                if event.id == open_id {
                    let _ = cx.update(open_or_focus_input_window);
                } else if event.id == quit_id {
                    let _ = cx.update(|cx| cx.quit());
                    return;
                } else if event.id == *select_icon_item.id() {
                    let enabled = select_icon_item.is_checked();
                    mouse_hook::set_select_icon_enabled(enabled);
                    if !enabled {
                        select_icon::hide();
                    }
                    if let Err(err) = update_settings(|s| s.select_icon_enabled = enabled) {
                        eprintln!("保存划词翻译开关失败: {err}");
                    }
                }
            }

            while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
                if event.state() != GlobalHotKeyState::Pressed {
                    continue;
                }

                if event.id == hotkeys.toggle_window {
                    let _ = cx.update(toggle_input_window);
                } else if Some(event.id) == hotkeys.capture_selection {
                    capture_selection_and_translate(cx).await;
                }
            }

            while let Some(event) = mouse_hook::try_recv_event() {
                match event {
                    MouseHookEvent::SelectionAt { x, y } => {
                        let generation = select_icon::show_at(x, y);
                        let timeout = cx.background_executor().timer(SELECT_ICON_TIMEOUT);
                        cx.background_executor()
                            .spawn(async move {
                                timeout.await;
                                select_icon::hide_if_generation(generation);
                            })
                            .detach();
                    }
                    MouseHookEvent::IconClicked => {
                        select_icon::hide();
                        capture_selection_and_translate(cx).await;
                    }
                    MouseHookEvent::DismissIcon => select_icon::hide(),
                }
            }

            if take_show_window_request() {
                let _ = cx.update(open_or_focus_input_window);
            }

            cx.background_executor()
                .timer(Duration::from_millis(80))
                .await;
        })
        .detach();
    });
}
