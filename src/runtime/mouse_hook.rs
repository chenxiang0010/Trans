//! 低级鼠标钩子：检测“按下-拖动-抬起”式的划选动作，
//! 通过通道通知主循环在光标附近弹出翻译图标。

#[cfg(target_os = "windows")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "windows")]
use std::sync::mpsc::{channel, Receiver, Sender};
#[cfg(target_os = "windows")]
use std::sync::{Mutex, OnceLock};

#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, POINT, WPARAM};
#[cfg(target_os = "windows")]
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, GetSystemMetrics, GetWindowThreadProcessId, SetWindowsHookExW,
    WindowFromPoint, MSLLHOOKSTRUCT, SM_CXDOUBLECLK, SM_CYDOUBLECLK, WH_MOUSE_LL, WM_LBUTTONDOWN,
    WM_LBUTTONUP,
};

#[cfg(target_os = "windows")]
use crate::runtime::text_probe;

/// 拖动至少这么多物理像素才认为是划选
#[cfg(target_os = "windows")]
const DRAG_MIN_DISTANCE: i32 = 15;
/// 按住至少这么久（毫秒）才认为是划选，过滤普通点击
#[cfg(target_os = "windows")]
const DRAG_MIN_DURATION_MS: u32 = 150;

#[cfg(target_os = "windows")]
pub enum MouseHookEvent {
    /// 在 (x, y)（屏幕物理坐标）附近完成了一次划选
    SelectionAt { x: i32, y: i32 },
    /// 用户点击了翻译图标（按下与抬起都落在图标矩形内）
    IconClicked,
    /// 用户点了图标以外的地方，收起图标
    DismissIcon,
}

#[cfg(target_os = "windows")]
static EVENT_SENDER: OnceLock<Sender<MouseHookEvent>> = OnceLock::new();
#[cfg(target_os = "windows")]
static EVENT_RECEIVER: OnceLock<Mutex<Receiver<MouseHookEvent>>> = OnceLock::new();
#[cfg(target_os = "windows")]
static SELECT_ICON_ENABLED: AtomicBool = AtomicBool::new(true);
/// 左键是否按在了图标上（用于识别对图标的完整点击）
#[cfg(target_os = "windows")]
static ICON_PRESSED: AtomicBool = AtomicBool::new(false);
/// 图标窗口当前的屏幕矩形 (left, top, right, bottom)；None 表示未显示
#[cfg(target_os = "windows")]
static ICON_RECT: Mutex<Option<(i32, i32, i32, i32)>> = Mutex::new(None);
/// 左键按下时的 (x, y, tick)
#[cfg(target_os = "windows")]
static DRAG_START: Mutex<Option<(i32, i32, u32)>> = Mutex::new(None);
/// 上一次左键按下的 (x, y, tick)，用于按系统参数识别双击
#[cfg(target_os = "windows")]
static LAST_CLICK_DOWN: Mutex<Option<(i32, i32, u32)>> = Mutex::new(None);
/// 本次按下构成了双击（在抬起时若未拖远则按“双击选词”触发）
#[cfg(target_os = "windows")]
static DOUBLE_CLICK_PENDING: AtomicBool = AtomicBool::new(false);
/// 双击选词的 UIA 校验请求通道（校验必须在钩子回调之外的线程做）
#[cfg(target_os = "windows")]
static VERIFY_SENDER: OnceLock<Sender<(i32, i32)>> = OnceLock::new();

#[cfg(target_os = "windows")]
pub fn set_select_icon_enabled(enabled: bool) {
    SELECT_ICON_ENABLED.store(enabled, Ordering::Relaxed);
}

#[cfg(target_os = "windows")]
pub fn set_icon_rect(rect: Option<(i32, i32, i32, i32)>) {
    if let Ok(mut guard) = ICON_RECT.lock() {
        *guard = rect;
    }
}

#[cfg(target_os = "windows")]
pub fn try_recv_event() -> Option<MouseHookEvent> {
    EVENT_RECEIVER.get()?.lock().ok()?.try_recv().ok()
}

/// 在独立线程安装 WH_MOUSE_LL 钩子并泵消息（低级钩子要求安装线程有消息循环）。
#[cfg(target_os = "windows")]
pub fn start_mouse_hook() {
    let (tx, rx) = channel();
    if EVENT_SENDER.set(tx).is_err() {
        return;
    }
    let _ = EVENT_RECEIVER.set(Mutex::new(rx));

    // 双击选词校验线程：确认双击点下确实是文本类元素才弹图标，
    // 避免在资源管理器空白处等非文本区域双击时误弹
    let (verify_tx, verify_rx) = channel::<(i32, i32)>();
    let _ = VERIFY_SENDER.set(verify_tx);
    std::thread::spawn(move || {
        for (x, y) in verify_rx {
            if text_probe::is_text_element_at(x, y) {
                send_event(MouseHookEvent::SelectionAt { x, y });
            }
        }
    });

    std::thread::spawn(|| unsafe {
        let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), std::ptr::null_mut(), 0);
        if hook.is_null() {
            eprintln!("安装鼠标钩子失败，划词翻译图标不可用");
            return;
        }

        let mut msg = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
    });
}

#[cfg(target_os = "windows")]
fn point_in_icon(x: i32, y: i32) -> bool {
    ICON_RECT
        .lock()
        .ok()
        .and_then(|guard| *guard)
        .is_some_and(|(left, top, right, bottom)| {
            x >= left && x <= right && y >= top && y <= bottom
        })
}

#[cfg(target_os = "windows")]
fn icon_visible() -> bool {
    ICON_RECT.lock().ok().and_then(|guard| *guard).is_some()
}

/// 系统双击判定的位置容差（SM_CXDOUBLECLK / SM_CYDOUBLECLK，通常为 4px）。
#[cfg(target_os = "windows")]
fn double_click_slop() -> (i32, i32) {
    static SLOP: OnceLock<(i32, i32)> = OnceLock::new();
    *SLOP.get_or_init(|| unsafe {
        (
            GetSystemMetrics(SM_CXDOUBLECLK).max(4),
            GetSystemMetrics(SM_CYDOUBLECLK).max(4),
        )
    })
}

/// 该坐标下的窗口是否属于本进程（自家窗口内的拖动不触发划词图标）。
#[cfg(target_os = "windows")]
fn is_own_window_at(x: i32, y: i32) -> bool {
    unsafe {
        let hwnd = WindowFromPoint(POINT { x, y });
        if hwnd.is_null() {
            return false;
        }

        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        pid == GetCurrentProcessId()
    }
}

#[cfg(target_os = "windows")]
fn send_event(event: MouseHookEvent) {
    if let Some(sender) = EVENT_SENDER.get() {
        let _ = sender.send(event);
    }
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn mouse_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let info = &*(lparam as *const MSLLHOOKSTRUCT);
        let (x, y) = (info.pt.x, info.pt.y);

        match wparam as u32 {
            WM_LBUTTONDOWN => {
                if point_in_icon(x, y) {
                    // 按在图标上：交给 WM_LBUTTONUP 判定完整点击，不记录拖动
                    ICON_PRESSED.store(true, Ordering::Relaxed);
                    if let Ok(mut guard) = DRAG_START.lock() {
                        *guard = None;
                    }
                } else {
                    ICON_PRESSED.store(false, Ordering::Relaxed);
                    if icon_visible() {
                        send_event(MouseHookEvent::DismissIcon);
                    }

                    // 双击判定：与上一次按下的间隔/距离都在系统双击参数内
                    let is_double = LAST_CLICK_DOWN
                        .lock()
                        .ok()
                        .and_then(|guard| *guard)
                        .is_some_and(|(px, py, ptime)| {
                            let (max_dx, max_dy) = double_click_slop();
                            info.time.wrapping_sub(ptime) <= GetDoubleClickTime()
                                && (x - px).abs() <= max_dx
                                && (y - py).abs() <= max_dy
                        });
                    DOUBLE_CLICK_PENDING.store(is_double, Ordering::Relaxed);
                    if let Ok(mut guard) = LAST_CLICK_DOWN.lock() {
                        *guard = Some((x, y, info.time));
                    }

                    if let Ok(mut guard) = DRAG_START.lock() {
                        *guard = Some((x, y, info.time));
                    }
                }
            }
            WM_LBUTTONUP => {
                if ICON_PRESSED.swap(false, Ordering::Relaxed) {
                    if point_in_icon(x, y) {
                        send_event(MouseHookEvent::IconClicked);
                    }
                } else {
                    let start = DRAG_START.lock().ok().and_then(|mut guard| guard.take());
                    let double_pending = DOUBLE_CLICK_PENDING.swap(false, Ordering::Relaxed);

                    if let Some((sx, sy, start_time)) = start {
                        let dragged = (x - sx).abs() >= DRAG_MIN_DISTANCE
                            || (y - sy).abs() >= DRAG_MIN_DISTANCE;
                        let long_enough =
                            info.time.wrapping_sub(start_time) >= DRAG_MIN_DURATION_MS;

                        if SELECT_ICON_ENABLED.load(Ordering::Relaxed) && !is_own_window_at(x, y) {
                            if dragged && long_enough {
                                send_event(MouseHookEvent::SelectionAt { x, y });
                            } else if double_pending && !dragged {
                                // 双击选词：先经 UIA 校验双击点确为文本元素再弹图标
                                if let Some(sender) = VERIFY_SENDER.get() {
                                    let _ = sender.send((x, y));
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}
