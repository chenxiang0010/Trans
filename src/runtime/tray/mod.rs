mod icon;
mod menu;

#[cfg(target_os = "windows")]
use tray_icon::{menu::CheckMenuItem, menu::MenuId, TrayIcon, TrayIconBuilder};

pub use icon::create_tray_icon;
pub use menu::build_tray_menu;

#[cfg(target_os = "windows")]
pub struct TrayState {
    pub _icon: TrayIcon,
}

#[cfg(target_os = "windows")]
impl gpui::Global for TrayState {}

#[cfg(target_os = "windows")]
pub struct TrayHandles {
    pub icon: TrayIcon,
    pub open_id: MenuId,
    pub quit_id: MenuId,
    pub select_icon_item: CheckMenuItem,
}

#[cfg(target_os = "windows")]
pub fn build_tray_icon(select_icon_enabled: bool) -> Result<TrayHandles, String> {
    let tray_menu = build_tray_menu(select_icon_enabled)?;
    let icon = create_tray_icon()?;
    let tray_icon = TrayIconBuilder::new()
        .with_icon(icon)
        .with_tooltip("Trans")
        .with_menu(Box::new(tray_menu.menu))
        .build()
        .map_err(|err| format!("创建托盘图标失败: {err}"))?;

    Ok(TrayHandles {
        icon: tray_icon,
        open_id: tray_menu.open_id,
        quit_id: tray_menu.quit_id,
        select_icon_item: tray_menu.select_icon_item,
    })
}
