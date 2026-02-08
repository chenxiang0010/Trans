use super::providers::{caiyun, tencent, volcengine, youdao};
use super::types::TranslateEngine;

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
