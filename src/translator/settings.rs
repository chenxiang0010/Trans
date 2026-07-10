use serde::{Deserialize, Serialize};

use super::types::TranslateEngine;

pub const DEFAULT_SOURCE_LANG: &str = "auto";
pub const DEFAULT_TARGET_LANG: &str = "zh";

#[derive(Serialize, Deserialize)]
pub struct AppSettings {
    pub engine: String,
    #[serde(default = "default_source_lang")]
    pub source_lang: String,
    #[serde(default = "default_target_lang")]
    pub target_lang: String,
    /// 划词翻译：选中文本后是否弹出翻译图标
    #[serde(default = "default_true")]
    pub select_icon_enabled: bool,
}

fn default_source_lang() -> String {
    DEFAULT_SOURCE_LANG.to_string()
}

fn default_target_lang() -> String {
    DEFAULT_TARGET_LANG.to_string()
}

fn default_true() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            engine: TranslateEngine::Caiyun.code().to_string(),
            source_lang: default_source_lang(),
            target_lang: default_target_lang(),
            select_icon_enabled: true,
        }
    }
}

impl AppSettings {
    pub fn engine(&self) -> TranslateEngine {
        TranslateEngine::from_code(&self.engine).unwrap_or(TranslateEngine::Caiyun)
    }
}

pub fn load_settings() -> AppSettings {
    let Some(path) = settings_file_path() else {
        return AppSettings::default();
    };

    let Ok(content) = std::fs::read_to_string(path) else {
        return AppSettings::default();
    };

    serde_json::from_str::<AppSettings>(&content).unwrap_or_default()
}

pub fn persist_settings(settings: &AppSettings) -> Result<(), String> {
    let path = settings_file_path().ok_or_else(|| "无法定位配置目录".to_string())?;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| format!("创建配置目录失败: {err}"))?;
    }

    let content = serde_json::to_string_pretty(settings)
        .map_err(|err| format!("序列化配置失败: {err}"))?;

    std::fs::write(&path, content).map_err(|err| format!("写入配置失败: {err}"))
}

/// 读取-修改-保存，避免多个写入方相互覆盖字段。
pub fn update_settings(update: impl FnOnce(&mut AppSettings)) -> Result<(), String> {
    let mut settings = load_settings();
    update(&mut settings);
    persist_settings(&settings)
}

fn settings_file_path() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Ok(app_data) = std::env::var("APPDATA") {
            return Some(
                std::path::PathBuf::from(app_data)
                    .join("Trans")
                    .join("settings.json"),
            );
        }

        None
    }

    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}
