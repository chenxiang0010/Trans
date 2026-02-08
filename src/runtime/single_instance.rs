#[cfg(target_os = "windows")]
use std::sync::OnceLock;

#[cfg(target_os = "windows")]
use windows_sys::Win32::{
    Foundation::{GetLastError, ERROR_ALREADY_EXISTS},
    System::Threading::CreateMutexW,
};

#[cfg(target_os = "windows")]
const SINGLE_INSTANCE_MUTEX_NAME: &str = "Global\\TransInputOnlyTranslatorSingleton";

#[cfg(target_os = "windows")]
static APP_MUTEX_HANDLE: OnceLock<isize> = OnceLock::new();

#[cfg(target_os = "windows")]
pub fn acquire_single_instance() -> bool {
    let mut name: Vec<u16> = SINGLE_INSTANCE_MUTEX_NAME.encode_utf16().collect();
    name.push(0);

    let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if mutex.is_null() {
        return true;
    }

    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if already_exists {
        return false;
    }

    let _ = APP_MUTEX_HANDLE.set(mutex as isize);
    true
}
