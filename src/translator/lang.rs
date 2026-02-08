use super::types::TranslateEngine;

pub fn normalize_lang(lang: &str) -> String {
    match lang.trim().to_ascii_lowercase().as_str() {
        "" => "auto".to_string(),
        "auto" => "auto".to_string(),
        "zh" | "zh-cn" | "zh_hans" | "chinese" | "cn" => "zh".to_string(),
        "en" | "en-us" | "en-gb" | "english" => "en".to_string(),
        other => other.to_string(),
    }
}

pub fn engine_lang(lang: &str, engine: TranslateEngine, is_target: bool) -> String {
    let normalized = normalize_lang(lang);
    match engine {
        TranslateEngine::Caiyun => normalized,
        TranslateEngine::Tencent => normalized,
        TranslateEngine::Volcengine => {
            if normalized == "zh-tw" {
                "zh".to_string()
            } else {
                normalized
            }
        }
        TranslateEngine::Youdao => match normalized.as_str() {
            "zh" => "zh-CHS".to_string(),
            "zh-tw" => "zh-CHT".to_string(),
            "auto" if is_target => "zh-CHS".to_string(),
            _ => normalized,
        },
    }
}
