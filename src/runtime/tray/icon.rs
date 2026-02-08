#[cfg(target_os = "windows")]
use std::path::PathBuf;

#[cfg(target_os = "windows")]
use tray_icon::Icon as TrayIconImage;

#[cfg(target_os = "windows")]
pub fn create_tray_icon() -> Result<TrayIconImage, String> {
    let mut candidate_paths = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            let mut path = PathBuf::from(exe_dir);
            path.push("assets");
            path.push("app.ico");
            candidate_paths.push(path);
        }
    }

    let mut cwd_path = PathBuf::from("assets");
    cwd_path.push("app.ico");
    candidate_paths.push(cwd_path);

    if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
        let mut path = PathBuf::from(manifest_dir);
        path.push("assets");
        path.push("app.ico");
        candidate_paths.push(path);
    }

    for path in candidate_paths {
        if path.exists() {
            if let Ok(icon) = TrayIconImage::from_path(&path, Some((16, 16))) {
                return Ok(icon);
            }
        }
    }

    create_fallback_tray_icon()
}

#[cfg(target_os = "windows")]
fn create_fallback_tray_icon() -> Result<TrayIconImage, String> {
    let width = 16u32;
    let height = 16u32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];

    for y in 0..height {
        for x in 0..width {
            let index = ((y * width + x) * 4) as usize;
            let border = x == 0 || y == 0 || x == width - 1 || y == height - 1;
            let is_t =
                (x == width / 2 && (3..=12).contains(&y)) || (y == 3 && (4..=12).contains(&x));

            let (r, g, b) = if is_t {
                (255, 255, 255)
            } else if border {
                (30, 64, 175)
            } else {
                (59, 130, 246)
            };

            rgba[index] = r;
            rgba[index + 1] = g;
            rgba[index + 2] = b;
            rgba[index + 3] = 255;
        }
    }

    TrayIconImage::from_rgba(rgba, width, height).map_err(|err| format!("创建托盘图标失败: {err}"))
}
