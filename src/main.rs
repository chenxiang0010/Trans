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
            return;
        }

        runtime::run_app();
    }
}
