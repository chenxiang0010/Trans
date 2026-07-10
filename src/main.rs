#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod translator;
mod ui;
mod runtime;

fn main() {
    #[cfg(not(target_os = "windows"))]
    {
        eprintln!("This app currently supports Windows only.");
        return;
    }

    #[cfg(target_os = "windows")]
    {
        if !runtime::acquire_single_instance() {
            // 已有实例在运行：通知它弹出窗口，然后退出
            runtime::notify_existing_instance();
            return;
        }

        runtime::run_app();
    }
}
