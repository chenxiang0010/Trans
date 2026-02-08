use std::time::Duration;

use reqwest::header::CONTENT_TYPE;
use serde::Serialize;
use serde_json::Value;

use crate::translator::lang::engine_lang;
use crate::translator::types::TranslateEngine;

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

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|err| format!("failed to create http client: {err}"))?;

    let response = client
        .post(VOLCENGINE_URL)
        .header(CONTENT_TYPE, "application/json")
        .json(&body)
        .send()
        .map_err(|err| format!("request failed: {err}"))?;

    let status = response.status();
    let response_text = response
        .text()
        .map_err(|err| format!("failed to read response body: {err}"))?;

    if !status.is_success() {
        return Err(format!(
            "Http Request Error\nHttp Status: {}\n{}",
            status, response_text
        ));
    }

    let value: Value = serde_json::from_str(&response_text)
        .map_err(|err| format!("invalid json response: {err}; body={response_text}"))?;

    if let Some(target) = value.get("translation").and_then(|v| v.as_str()) {
        return Ok(target.to_string());
    }

    Err(format!("missing translation field in response: {response_text}"))
}
