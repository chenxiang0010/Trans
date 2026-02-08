use gpui::*;
use gpui_component::Root;

use crate::runtime::state::RuntimeState;
use crate::ui::TranslatorView;

#[cfg(target_os = "windows")]
use raw_window_handle::RawWindowHandle;
#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::HWND;
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SetWindowPos, ShowWindowAsync, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE,
    SW_SHOWNORMAL,
};

pub fn open_or_focus_input_window(cx: &mut App) {
    let (existing_window, existing_view) =
        cx.update_global(|state: &mut RuntimeState, _| (state.window, state.view.clone()));

    if let Some(handle) = existing_window {
        let view = existing_view.clone();
        if handle
            .update(cx, |_, window, cx| {
                show_window_from_tray(window);
                set_window_always_on_top(window);
                cx.activate(false);
                window.activate_window();

                if let Some(view) = view.and_then(|v| v.upgrade()) {
                    view.update(cx, |view, cx| {
                        view.focus_input(window, cx);
                    });
                }
            })
            .is_ok()
        {
            return;
        }
    }

    let bounds = Bounds::centered(None, size(px(620.0), px(680.0)), cx);

    if let Ok(window_handle) = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |window, cx| {
            let view = cx.new(|cx| TranslatorView::new(window, cx));
            let weak = view.downgrade();

            set_window_always_on_top(window);

            window.on_window_should_close(cx, |window, _| {
                hide_window_to_tray(window);
                false
            });

            cx.update_global(|state: &mut RuntimeState, _| {
                state.view = Some(weak);
            });

            cx.new(|cx| Root::new(view, window, cx))
        },
    ) {
        cx.update_global(|state: &mut RuntimeState, _| {
            state.window = Some(window_handle.into());
        });
        cx.activate(true);
    }
}

#[cfg(target_os = "windows")]
fn hide_window_to_tray(window: &Window) {
    let Some(hwnd) = window_hwnd(window) else {
        return;
    };

    unsafe {
        ShowWindowAsync(hwnd, SW_HIDE);
    }
}

#[cfg(target_os = "windows")]
fn show_window_from_tray(window: &Window) {
    let Some(hwnd) = window_hwnd(window) else {
        return;
    };

    unsafe {
        ShowWindowAsync(hwnd, SW_SHOWNORMAL);
    }
}

#[cfg(target_os = "windows")]
fn set_window_always_on_top(window: &Window) {
    let Some(hwnd) = window_hwnd(window) else {
        return;
    };

    unsafe {
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags);
    }
}

#[cfg(target_os = "windows")]
fn window_hwnd(window: &Window) -> Option<HWND> {
    let window_handle = raw_window_handle::HasWindowHandle::window_handle(window).ok()?;
    let raw = window_handle.as_raw();
    let RawWindowHandle::Win32(win32) = raw else {
        return None;
    };

    Some(win32.hwnd.get() as HWND)
}
