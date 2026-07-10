#[cfg(target_os = "windows")]
use std::time::Duration;

#[cfg(target_os = "windows")]
use gpui::AsyncApp;

#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL, VK_MENU,
};

#[cfg(target_os = "windows")]
use crate::runtime::window::{open_input_window_with_text, open_or_focus_input_window};

#[cfg(target_os = "windows")]
const VK_C: u16 = 0x43;

#[cfg(target_os = "windows")]
fn key_event(vk: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// 向前台窗口发送 Ctrl+C，复制当前选中内容。
///
/// 若经热键触发，用户此刻还按着 Ctrl+Alt，先合成释放 Alt，
/// 否则目标程序收到的是 Ctrl+Alt+C 而不是复制。
#[cfg(target_os = "windows")]
pub fn send_copy_shortcut() {
    let inputs = [
        key_event(VK_MENU, KEYEVENTF_KEYUP),
        key_event(VK_CONTROL, 0),
        key_event(VK_C, 0),
        key_event(VK_C, KEYEVENTF_KEYUP),
        key_event(VK_CONTROL, KEYEVENTF_KEYUP),
    ];

    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

/// 划词翻译：模拟 Ctrl+C 复制选中文本，等剪贴板更新后取词翻译。
#[cfg(target_os = "windows")]
pub async fn capture_selection_and_translate(cx: &mut AsyncApp) {
    let before = clipboard_text(cx);

    send_copy_shortcut();

    // 等目标程序把选中内容写进剪贴板（最多约 420ms）
    let mut captured = None;
    for _ in 0..6 {
        cx.background_executor()
            .timer(Duration::from_millis(70))
            .await;

        let current = clipboard_text(cx);
        if current.as_deref().unwrap_or("").trim().is_empty() {
            continue;
        }
        if current != before {
            captured = current;
            break;
        }
        // 剪贴板没变化：可能选中内容与原剪贴板相同，留作保底
        captured = current;
    }

    let _ = cx.update(|cx| match captured {
        Some(text) => open_input_window_with_text(cx, text),
        None => open_or_focus_input_window(cx),
    });
}

#[cfg(target_os = "windows")]
fn clipboard_text(cx: &mut AsyncApp) -> Option<String> {
    cx.update(|cx| cx.read_from_clipboard().and_then(|item| item.text()))
        .ok()
        .flatten()
        .filter(|text| !text.trim().is_empty())
}
