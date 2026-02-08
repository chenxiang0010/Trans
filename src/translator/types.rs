pub const ENGINE_OPTIONS: [TranslateEngine; 4] = [
    TranslateEngine::Caiyun,
    TranslateEngine::Tencent,
    TranslateEngine::Volcengine,
    TranslateEngine::Youdao,
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TranslateEngine {
    Caiyun,
    Tencent,
    Volcengine,
    Youdao,
}

impl TranslateEngine {
    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "caiyun" => Some(Self::Caiyun),
            "tencent" => Some(Self::Tencent),
            "volcengine" => Some(Self::Volcengine),
            "youdao" => Some(Self::Youdao),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Caiyun => "caiyun",
            Self::Tencent => "tencent",
            Self::Volcengine => "volcengine",
            Self::Youdao => "youdao",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Caiyun => "彩云",
            Self::Tencent => "腾讯",
            Self::Volcengine => "火山",
            Self::Youdao => "有道",
        }
    }

    pub fn picker_label(self) -> String {
        format!("翻译引擎：{} ({}) ▾", self.label(), self.code())
    }

    pub fn option_label(self) -> String {
        format!("{} ({})", self.label(), self.code())
    }
}
