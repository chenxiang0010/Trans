#[cfg(target_os = "windows")]
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyManager,
};

#[cfg(target_os = "windows")]
pub struct HotkeyState {
    pub _manager: GlobalHotKeyManager,
}

#[cfg(target_os = "windows")]
impl gpui::Global for HotkeyState {}

#[cfg(target_os = "windows")]
pub struct RegisteredHotkeys {
    /// Ctrl+Alt+X：显示/隐藏输入翻译窗口
    pub toggle_window: u32,
    /// Ctrl+Alt+Z：抓取选中文本并翻译（注册失败时为 None）
    pub capture_selection: Option<u32>,
}

#[cfg(target_os = "windows")]
pub fn register_hotkeys() -> Result<(GlobalHotKeyManager, RegisteredHotkeys), String> {
    let manager = GlobalHotKeyManager::new().map_err(|err| format!("初始化全局热键失败: {err}"))?;

    let toggle = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyX);
    let toggle_id = toggle.id();
    manager
        .register(toggle)
        .map_err(|err| format!("注册 Ctrl+Alt+X 失败: {err}"))?;

    let capture = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyZ);
    let capture_id = capture.id();
    let capture_selection = match manager.register(capture) {
        Ok(()) => Some(capture_id),
        Err(err) => {
            eprintln!("注册 Ctrl+Alt+Z 失败（划词翻译热键不可用）: {err}");
            None
        }
    };

    Ok((
        manager,
        RegisteredHotkeys {
            toggle_window: toggle_id,
            capture_selection,
        },
    ))
}
