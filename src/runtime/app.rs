use std::time::Duration;

use gpui::*;
use gpui_component::input::Enter;

use crate::runtime::hotkey::{register_open_hotkey, HotkeyState};
use crate::runtime::state::RuntimeState;
use crate::runtime::tray::{build_tray_icon, TrayState};
use crate::runtime::window::open_or_focus_input_window;

#[cfg(target_os = "windows")]
use global_hotkey::GlobalHotKeyEvent;
#[cfg(target_os = "windows")]
use tray_icon::menu::MenuEvent;

#[cfg(target_os = "windows")]
pub fn run_app() {
    let app = Application::new().with_assets(gpui_component_assets::Assets);

    app.run(|cx: &mut App| {
        gpui_component::init(cx);
        cx.bind_keys([KeyBinding::new(
            "ctrl-enter",
            Enter { secondary: true },
            Some("Input"),
        )]);
        cx.set_global(RuntimeState::default());
        let _window_close_sub = cx.on_window_closed(|cx| {
            cx.update_global(|state: &mut RuntimeState, _| {
                state.window = None;
                state.view = None;
            });
        });

        let (tray_icon, open_id, quit_id) = match build_tray_icon() {
            Ok(value) => value,
            Err(err) => {
                eprintln!("{err}");
                return;
            }
        };

        let (hotkey_manager, open_hotkey_id) = match register_open_hotkey() {
            Ok(value) => value,
            Err(err) => {
                eprintln!("{err}");
                return;
            }
        };

        cx.set_global(TrayState { _icon: tray_icon });
        cx.set_global(HotkeyState {
            _manager: hotkey_manager,
        });

        cx.spawn(async move |cx| loop {
            while let Ok(event) = MenuEvent::receiver().try_recv() {
                if event.id == open_id {
                    let _ = cx.update(open_or_focus_input_window);
                } else if event.id == quit_id {
                    let _ = cx.update(|cx| cx.quit());
                    return;
                }
            }

            while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
                if event.id == open_hotkey_id {
                    let _ = cx.update(open_or_focus_input_window);
                }
            }

            cx.background_executor()
                .timer(Duration::from_millis(80))
                .await;
        })
        .detach();
    });
}
