use serde::{Deserialize, Serialize};

use super::types::TranslateEngine;

#[derive(Serialize, Deserialize)]
struct AppSettings {
    engine: String,
}

pub fn load_persisted_engine() -> TranslateEngine {
    let Some(path) = settings_file_path() else {
        return TranslateEngine::Caiyun;
    };

    let Ok(content) = std::fs::read_to_string(path) else {
        return TranslateEngine::Caiyun;
    };

    let Ok(settings) = serde_json::from_str::<AppSettings>(&content) else {
        return TranslateEngine::Caiyun;
    };

    TranslateEngine::from_code(&settings.engine).unwrap_or(TranslateEngine::Caiyun)
}

pub fn persist_selected_engine(engine: TranslateEngine) -> Result<(), String> {
    let path = settings_file_path().ok_or_else(|| "无法定位配置目录".to_string())?;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| format!("创建配置目录失败: {err}"))?;
    }

    let settings = AppSettings {
        engine: engine.code().to_string(),
    };
    let content =
        serde_json::to_string_pretty(&settings).map_err(|err| format!("序列化配置失败: {err}"))?;

    std::fs::write(&path, content).map_err(|err| format!("写入配置失败: {err}"))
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
