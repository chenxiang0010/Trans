use std::time::Duration;

use reqwest::header::USER_AGENT;
use serde_json::Value;

use crate::translator::lang::engine_lang;
use crate::translator::types::TranslateEngine;

const TENCENT_URL: &str = "https://wxapp.translator.qq.com/api/translate";
const TENCENT_UA: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 16_3_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 MicroMessenger/8.0.32(0x18002035) NetType/WIFI Language/zh_TW";
const TENCENT_REFERER: &str = "https://servicewechat.com/wxb1070eabc6f9107e/117/page-frame.html";

pub fn translate(text: &str, from: &str, to: &str) -> Result<String, String> {
    let source = text.trim();
    if source.is_empty() {
        return Err("text is empty".to_string());
    }

    let from = engine_lang(from, TranslateEngine::Tencent, false);
    let to = engine_lang(to, TranslateEngine::Tencent, true);

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|err| format!("failed to create http client: {err}"))?;

    let response = client
        .get(TENCENT_URL)
        .header(USER_AGENT, TENCENT_UA)
        .header("referer", TENCENT_REFERER)
        .query(&[
            ("source", "auto"),
            ("target", "auto"),
            ("sourceText", source),
            ("platform", "WeChat_APP"),
            ("guid", "oqdgX0SIwhvM0TmqzTHghWBvfk22"),
            ("candidateLangs", &format!("{from}|{to}")),
        ])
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

    if let Some(target) = value.get("targetText").and_then(|v| v.as_str()) {
        return Ok(target.to_string());
    }

    Err(format!("missing targetText field in response: {response_text}"))
}
