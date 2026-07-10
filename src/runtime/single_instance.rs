#[cfg(target_os = "windows")]
use std::sync::OnceLock;

#[cfg(target_os = "windows")]
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, WAIT_OBJECT_0},
    System::Threading::{
        CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
    },
};

#[cfg(target_os = "windows")]
const SINGLE_INSTANCE_MUTEX_NAME: &str = "Global\\TransInputOnlyTranslatorSingleton";
#[cfg(target_os = "windows")]
const SHOW_WINDOW_EVENT_NAME: &str = "Global\\TransShowWindowEvent";

#[cfg(target_os = "windows")]
static APP_MUTEX_HANDLE: OnceLock<isize> = OnceLock::new();
#[cfg(target_os = "windows")]
static SHOW_EVENT_HANDLE: OnceLock<isize> = OnceLock::new();

#[cfg(target_os = "windows")]
fn wide_name(name: &str) -> Vec<u16> {
    let mut wide: Vec<u16> = name.encode_utf16().collect();
    wide.push(0);
    wide
}

#[cfg(target_os = "windows")]
pub fn acquire_single_instance() -> bool {
    let name = wide_name(SINGLE_INSTANCE_MUTEX_NAME);

    let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if mutex.is_null() {
        return true;
    }

    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if already_exists {
        return false;
    }

    let _ = APP_MUTEX_HANDLE.set(mutex as isize);

    // 创建“唤起窗口”事件，供后续重复启动的进程发信号
    let event_name = wide_name(SHOW_WINDOW_EVENT_NAME);
    let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, event_name.as_ptr()) };
    if !event.is_null() {
        let _ = SHOW_EVENT_HANDLE.set(event as isize);
    }

    true
}

/// 重复启动时通知已运行实例弹出窗口。
#[cfg(target_os = "windows")]
pub fn notify_existing_instance() {
    let event_name = wide_name(SHOW_WINDOW_EVENT_NAME);

    unsafe {
        let event = OpenEventW(EVENT_MODIFY_STATE, 0, event_name.as_ptr());
        if !event.is_null() {
            SetEvent(event);
            CloseHandle(event);
        }
    }
}

/// 轮询是否收到“唤起窗口”请求（事件为自动重置，读到即消费）。
#[cfg(target_os = "windows")]
pub fn take_show_window_request() -> bool {
    let Some(&handle) = SHOW_EVENT_HANDLE.get() else {
        return false;
    };

    unsafe { WaitForSingleObject(handle as *mut core::ffi::c_void, 0) == WAIT_OBJECT_0 }
}
