use gpui::SharedString;
use gpui_component::select::SelectItem;

use crate::translator::TranslateEngine;

pub const SOURCE_LANG_OPTIONS: [(&str, &str); 22] = [
    ("auto", "自动识别"),
    ("ar", "阿拉伯语"),
    ("zh", "中文（简体）"),
    ("zh-tw", "中文（繁体）"),
    ("en", "英语"),
    ("fr", "法语"),
    ("de", "德语"),
    ("el", "希腊语"),
    ("id", "印尼语"),
    ("it", "意大利语"),
    ("ja", "日语"),
    ("ko", "韩语"),
    ("pl", "波兰语"),
    ("pt", "葡萄牙语"),
    ("ru", "俄语"),
    ("es", "西班牙语"),
    ("no", "挪威语"),
    ("sw", "斯瓦希里语"),
    ("th", "泰语"),
    ("tr", "土耳其语"),
    ("vi", "越南语"),
    ("hi", "印地语"),
];

pub const TARGET_LANG_OPTIONS: [(&str, &str); 21] = [
    ("zh", "中文（简体）"),
    ("zh-tw", "中文（繁体）"),
    ("en", "英语"),
    ("ar", "阿拉伯语"),
    ("fr", "法语"),
    ("de", "德语"),
    ("el", "希腊语"),
    ("id", "印尼语"),
    ("it", "意大利语"),
    ("ja", "日语"),
    ("ko", "韩语"),
    ("pl", "波兰语"),
    ("pt", "葡萄牙语"),
    ("ru", "俄语"),
    ("es", "西班牙语"),
    ("no", "挪威语"),
    ("sw", "斯瓦希里语"),
    ("th", "泰语"),
    ("tr", "土耳其语"),
    ("vi", "越南语"),
    ("hi", "印地语"),
];

#[derive(Clone)]
pub struct LangItem {
    pub code: &'static str,
    pub label: &'static str,
}

impl SelectItem for LangItem {
    type Value = &'static str;

    fn title(&self) -> SharedString {
        SharedString::from(self.label)
    }

    fn value(&self) -> &Self::Value {
        &self.code
    }

    fn matches(&self, query: &str) -> bool {
        let query = query.to_lowercase();
        self.label.contains(query.as_str()) || self.code.contains(query.as_str())
    }
}

pub fn source_lang_items() -> Vec<LangItem> {
    SOURCE_LANG_OPTIONS
        .iter()
        .map(|&(code, label)| LangItem { code, label })
        .collect()
}

pub fn target_lang_items() -> Vec<LangItem> {
    TARGET_LANG_OPTIONS
        .iter()
        .map(|&(code, label)| LangItem { code, label })
        .collect()
}

pub fn lang_label(code: &str) -> &'static str {
    SOURCE_LANG_OPTIONS
        .iter()
        .find(|(candidate, _)| *candidate == code)
        .map(|(_, label)| *label)
        .unwrap_or("未知")
}

#[derive(Clone)]
pub struct EngineItem(pub TranslateEngine);

impl SelectItem for EngineItem {
    type Value = TranslateEngine;

    fn title(&self) -> SharedString {
        SharedString::from(self.0.label())
    }

    fn value(&self) -> &Self::Value {
        &self.0
    }
}
