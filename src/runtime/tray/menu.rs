#[cfg(target_os = "windows")]
use tray_icon::menu::{CheckMenuItem, Menu, MenuId, MenuItem};

#[cfg(target_os = "windows")]
pub struct TrayMenu {
    pub menu: Menu,
    pub open_id: MenuId,
    pub quit_id: MenuId,
    pub select_icon_item: CheckMenuItem,
}

#[cfg(target_os = "windows")]
pub fn build_tray_menu(select_icon_enabled: bool) -> Result<TrayMenu, String> {
    let menu = Menu::new();
    let open_item = MenuItem::new("打开输入翻译", true, None);
    let select_icon_item = CheckMenuItem::new("划词翻译", true, select_icon_enabled, None);
    let quit_item = MenuItem::new("退出", true, None);

    menu.append_items(&[&open_item, &select_icon_item, &quit_item])
        .map_err(|err| format!("创建托盘菜单失败: {err}"))?;

    Ok(TrayMenu {
        menu,
        open_id: open_item.id().clone(),
        quit_id: quit_item.id().clone(),
        select_icon_item,
    })
}
