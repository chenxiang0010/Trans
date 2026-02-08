#[cfg(target_os = "windows")]
use tray_icon::menu::{Menu, MenuId, MenuItem};

#[cfg(target_os = "windows")]
pub fn build_tray_menu() -> Result<(Menu, MenuId, MenuId), String> {
    let menu = Menu::new();
    let open_item = MenuItem::new("打开输入翻译", true, None);
    let quit_item = MenuItem::new("退出", true, None);

    menu.append_items(&[&open_item, &quit_item])
        .map_err(|err| format!("创建托盘菜单失败: {err}"))?;

    Ok((menu, open_item.id().clone(), quit_item.id().clone()))
}
