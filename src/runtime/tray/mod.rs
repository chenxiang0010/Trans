mod icon;
mod menu;

#[cfg(target_os = "windows")]
use tray_icon::{menu::MenuId, TrayIcon, TrayIconBuilder};

pub use icon::create_tray_icon;
pub use menu::build_tray_menu;

#[cfg(target_os = "windows")]
pub struct TrayState {
    pub _icon: TrayIcon,
}

#[cfg(target_os = "windows")]
impl gpui::Global for TrayState {}

#[cfg(target_os = "windows")]
pub fn build_tray_icon() -> Result<(TrayIcon, MenuId, MenuId), String> {
    let (menu, open_id, quit_id) = build_tray_menu()?;
    let icon = create_tray_icon()?;
    let tray_icon = TrayIconBuilder::new()
        .with_icon(icon)
        .with_tooltip("Trans")
        .with_menu(Box::new(menu))
        .build()
        .map_err(|err| format!("创建托盘图标失败: {err}"))?;

    Ok((tray_icon, open_id, quit_id))
}
