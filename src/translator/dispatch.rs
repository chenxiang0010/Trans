use super::providers::{caiyun, tencent, volcengine, youdao};
use super::types::{TranslateEngine, ENGINE_OPTIONS};

pub struct TranslationOutcome {
    pub text: String,
    pub engine: TranslateEngine,
    pub fell_back: bool,
}

pub fn translate_with_engine(
    text: &str,
    from: &str,
    to: &str,
    engine: TranslateEngine,
) -> Result<String, String> {
    match engine {
        TranslateEngine::Caiyun => caiyun::translate(text, from, to),
        TranslateEngine::Tencent => tencent::translate(text, from, to),
        TranslateEngine::Volcengine => volcengine::translate(text, from, to),
        TranslateEngine::Youdao => youdao::translate(text, from, to),
    }
}

/// 先用首选引擎翻译，失败后依次尝试其余引擎。
pub fn translate_with_fallback(
    text: &str,
    from: &str,
    to: &str,
    preferred: TranslateEngine,
) -> Result<TranslationOutcome, String> {
    let chain = std::iter::once(preferred).chain(
        ENGINE_OPTIONS
            .iter()
            .copied()
            .filter(|engine| *engine != preferred),
    );

    let mut errors = Vec::new();
    for engine in chain {
        match translate_with_engine(text, from, to, engine) {
            Ok(text) => {
                return Ok(TranslationOutcome {
                    text,
                    engine,
                    fell_back: engine != preferred,
                })
            }
            Err(err) => errors.push(format!("[{}] {}", engine.label(), err)),
        }
    }

    Err(errors.join("\n"))
}
