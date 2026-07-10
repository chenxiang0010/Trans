mod dispatch;
mod lang;
mod providers;
mod settings;
mod types;
mod utils;

pub use dispatch::translate_with_fallback;
pub use settings::{load_settings, update_settings, DEFAULT_SOURCE_LANG, DEFAULT_TARGET_LANG};
pub use types::{TranslateEngine, ENGINE_OPTIONS};
