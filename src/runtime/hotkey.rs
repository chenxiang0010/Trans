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
pub fn register_open_hotkey() -> Result<(GlobalHotKeyManager, u32), String> {
    let manager = GlobalHotKeyManager::new().map_err(|err| format!("初始化全局热键失败: {err}"))?;
    let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyX);
    let hotkey_id = hotkey.id();

    manager
        .register(hotkey)
        .map_err(|err| format!("注册 Ctrl+Alt+X 失败: {err}"))?;

    Ok((manager, hotkey_id))
}
