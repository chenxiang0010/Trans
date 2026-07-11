//! 划词翻译悬浮图标：纯 Win32 分层窗口（UpdateLayeredWindow），
//! 内容就是应用图标（assets/app.png，与托盘同源），带逐像素透明。
//!
//! 不用 gpui 窗口的原因：gpui 对“隐藏创建、由外部 Win32 调用显示”的窗口
//! 既不应用初始 bounds，也可能不重绘（会显示成默认大小或残帧）。
//! 这个图标是 28px 的静态贴图，分层窗口是最直接可靠的实现。
//!
//! 窗口带 WS_EX_NOACTIVATE，显示与点击都不会抢走源窗口焦点（否则选区会消失）。
//! 点击判定由 mouse_hook 依据图标矩形直接判定（MouseHookEvent::IconClicked），
//! 本窗口只负责“显示/隐藏”，不处理任何输入。

#[cfg(target_os = "windows")]
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
#[cfg(target_os = "windows")]
use std::sync::{Mutex, OnceLock};

#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
    AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
    DIB_RGB_COLORS,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, GetWindowRect, LoadCursorW,
    RegisterClassW, ShowWindowAsync, TranslateMessage, UpdateLayeredWindow, IDC_ARROW, SW_HIDE,
    SW_SHOWNOACTIVATE, ULW_ALPHA, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP,
};

use crate::runtime::mouse_hook;

#[cfg(target_os = "windows")]
static ICON_HWND: AtomicIsize = AtomicIsize::new(0);
#[cfg(target_os = "windows")]
static SHOW_GENERATION: AtomicU64 = AtomicU64::new(0);
/// 缓存的缩放位图（尺寸，预乘 BGRA 像素），避免每次显示都重新缩放
#[cfg(target_os = "windows")]
static SCALED_CACHE: Mutex<Option<(i32, Vec<u8>)>> = Mutex::new(None);

/// 图标窗口的逻辑尺寸（DPI=100% 时的像素）
#[cfg(target_os = "windows")]
const ICON_SIZE: i32 = 28;
/// 图标相对光标的偏移（物理像素）
#[cfg(target_os = "windows")]
const CURSOR_OFFSET: i32 = 14;

/// 解码内嵌的应用图标 PNG（与托盘同源），返回 (宽, 高, RGBA)。
#[cfg(target_os = "windows")]
fn source_rgba() -> &'static (u32, u32, Vec<u8>) {
    static SOURCE: OnceLock<(u32, u32, Vec<u8>)> = OnceLock::new();
    SOURCE.get_or_init(|| {
        match image::load_from_memory(include_bytes!("../../assets/app.png")) {
            Ok(decoded) => {
                let rgba = decoded.to_rgba8();
                let (width, height) = rgba.dimensions();
                (width, height, rgba.into_raw())
            }
            Err(err) => {
                eprintln!("解码 app.png 失败，划词图标使用纯色占位: {err}");
                // 纯色占位：主题蓝的圆角方块
                let size = 32u32;
                let mut rgba = vec![0u8; (size * size * 4) as usize];
                for pixel in rgba.chunks_exact_mut(4) {
                    pixel.copy_from_slice(&[59, 130, 246, 255]);
                }
                (size, size, rgba)
            }
        }
    })
}

/// 生成目标尺寸的预乘 BGRA 位图（UpdateLayeredWindow 要求预乘 alpha）。
#[cfg(target_os = "windows")]
fn scaled_premultiplied_bgra(target: i32) -> Vec<u8> {
    let (src_w, src_h, src) = source_rgba();
    let resized = image::imageops::resize(
        &image::RgbaImage::from_raw(*src_w, *src_h, src.clone()).expect("valid source rgba"),
        target as u32,
        target as u32,
        image::imageops::FilterType::Lanczos3,
    );

    let mut bgra = resized.into_raw();
    for pixel in bgra.chunks_exact_mut(4) {
        let (r, g, b, a) = (pixel[0] as u32, pixel[1] as u32, pixel[2] as u32, pixel[3] as u32);
        // RGBA -> 预乘 BGRA
        pixel[0] = ((b * a + 127) / 255) as u8;
        pixel[1] = ((g * a + 127) / 255) as u8;
        pixel[2] = ((r * a + 127) / 255) as u8;
        pixel[3] = a as u8;
    }
    bgra
}

/// 在独立线程创建分层窗口并泵消息（窗口消息需要归属线程处理）。
#[cfg(target_os = "windows")]
pub fn start_icon_window() {
    std::thread::spawn(|| unsafe {
        let class_name: Vec<u16> = "TransSelectIcon\0".encode_utf16().collect();
        let hinstance = GetModuleHandleW(std::ptr::null());

        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(DefWindowProcW);
        wc.hInstance = hinstance;
        wc.lpszClassName = class_name.as_ptr();
        // hCursor 不能为 NULL：DefWindowProc 对 WM_SETCURSOR 只应用类光标，
        // 本线程又从不调 SetCursor，留空会导致 hover 时一直显示系统忙碌圈。
        wc.hCursor = LoadCursorW(std::ptr::null_mut(), IDC_ARROW);
        if RegisterClassW(&wc) == 0 {
            eprintln!("注册划词图标窗口类失败");
            return;
        }

        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class_name.as_ptr(),
            std::ptr::null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinstance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            eprintln!("创建划词图标窗口失败");
            return;
        }
        ICON_HWND.store(hwnd as isize, Ordering::Relaxed);

        let mut msg = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

/// 把图标位图与位置一起提交给分层窗口（UpdateLayeredWindow 同时完成移动、定尺寸与绘制）。
#[cfg(target_os = "windows")]
unsafe fn update_layered_icon(hwnd: HWND, x: i32, y: i32, physical: i32) -> bool {
    let bgra = {
        let mut cache = SCALED_CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        match cache.as_ref() {
            Some((cached_size, pixels)) if *cached_size == physical => pixels.clone(),
            _ => {
                let pixels = scaled_premultiplied_bgra(physical);
                *cache = Some((physical, pixels.clone()));
                pixels
            }
        }
    };

    let screen_dc = GetDC(std::ptr::null_mut());
    if screen_dc.is_null() {
        return false;
    }
    let mem_dc = CreateCompatibleDC(screen_dc);

    let mut bi: BITMAPINFO = std::mem::zeroed();
    bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = physical;
    bi.bmiHeader.biHeight = -physical; // 负数 = 自上而下
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;

    let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
    let hbmp = CreateDIBSection(mem_dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
    let mut ok = false;

    if !hbmp.is_null() && !bits.is_null() {
        std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
        let old = SelectObject(mem_dc, hbmp);

        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let dst = POINT { x, y };
        let size = SIZE {
            cx: physical,
            cy: physical,
        };
        let src = POINT { x: 0, y: 0 };

        ok = UpdateLayeredWindow(
            hwnd,
            screen_dc,
            &dst,
            &size,
            mem_dc,
            &src,
            0,
            &blend,
            ULW_ALPHA,
        ) != 0;

        SelectObject(mem_dc, old);
    }

    if !hbmp.is_null() {
        DeleteObject(hbmp);
    }
    DeleteDC(mem_dc);
    ReleaseDC(std::ptr::null_mut(), screen_dc);
    ok
}

/// 在屏幕坐标 (x, y) 附近显示图标，返回本次显示的代号（用于超时自动隐藏）。
#[cfg(target_os = "windows")]
pub fn show_at(x: i32, y: i32) -> u64 {
    let generation = SHOW_GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
    let hwnd = ICON_HWND.load(Ordering::Relaxed);
    if hwnd == 0 {
        return generation;
    }
    let hwnd = hwnd as HWND;

    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        let scale = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
        let physical = (ICON_SIZE as f32 * scale).round() as i32;

        if !update_layered_icon(hwnd, x + CURSOR_OFFSET, y + CURSOR_OFFSET, physical) {
            return generation;
        }
        ShowWindowAsync(hwnd, SW_SHOWNOACTIVATE);

        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rect) != 0 {
            mouse_hook::set_icon_rect(Some((rect.left, rect.top, rect.right, rect.bottom)));
        }
    }

    generation
}

#[cfg(target_os = "windows")]
pub fn hide() {
    mouse_hook::set_icon_rect(None);

    let hwnd = ICON_HWND.load(Ordering::Relaxed);
    if hwnd == 0 {
        return;
    }

    unsafe {
        ShowWindowAsync(hwnd as HWND, SW_HIDE);
    }
}

/// 仅当没有更新的显示请求时隐藏（防止旧的超时任务收起新图标）。
#[cfg(target_os = "windows")]
pub fn hide_if_generation(generation: u64) {
    if SHOW_GENERATION.load(Ordering::Relaxed) == generation {
        hide();
    }
}

#[cfg(not(target_os = "windows"))]
pub fn hide() {}
