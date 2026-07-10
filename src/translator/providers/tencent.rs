use reqwest::header::USER_AGENT;

use crate::translator::lang::engine_lang;
use crate::translator::types::TranslateEngine;
use crate::translator::utils::{http_client, parse_json, read_success_text};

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

    let response = http_client()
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

    let response_text = read_success_text(response)?;
    let value = parse_json(&response_text)?;

    if let Some(target) = value.get("targetText").and_then(|v| v.as_str()) {
        return Ok(target.to_string());
    }

    Err(format!("missing targetText field in response: {response_text}"))
}
