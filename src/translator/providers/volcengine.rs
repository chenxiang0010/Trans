use reqwest::header::CONTENT_TYPE;
use serde::Serialize;

use crate::translator::lang::engine_lang;
use crate::translator::types::TranslateEngine;
use crate::translator::utils::{http_client, parse_json, read_success_text};

const VOLCENGINE_URL: &str = "https://translate.volcengine.com/crx/translate/v1";

#[derive(Serialize)]
struct VolcengineRequestBody<'a> {
    source_language: &'a str,
    target_language: &'a str,
    text: &'a str,
}

pub fn translate(text: &str, from: &str, to: &str) -> Result<String, String> {
    let source = text.trim();
    if source.is_empty() {
        return Err("text is empty".to_string());
    }

    let source_language = engine_lang(from, TranslateEngine::Volcengine, false);
    let target_language = engine_lang(to, TranslateEngine::Volcengine, true);

    let body = VolcengineRequestBody {
        source_language: &source_language,
        target_language: &target_language,
        text: source,
    };

    let response = http_client()
        .post(VOLCENGINE_URL)
        .header(CONTENT_TYPE, "application/json")
        .json(&body)
        .send()
        .map_err(|err| format!("request failed: {err}"))?;

    let response_text = read_success_text(response)?;
    let value = parse_json(&response_text)?;

    if let Some(target) = value.get("translation").and_then(|v| v.as_str()) {
        return Ok(target.to_string());
    }

    Err(format!("missing translation field in response: {response_text}"))
}
