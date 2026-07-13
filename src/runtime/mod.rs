mod app;
mod capture;
mod hotkey;
mod mouse_hook;
mod select_icon;
mod single_instance;
mod state;
mod text_probe;
mod tray;
mod window;

pub use app::run_app;
pub use single_instance::{acquire_single_instance, notify_existing_instance};
pub use window::hide_window_to_tray as hide_translator_window;
