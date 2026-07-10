use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE, USER_AGENT};
use serde::Serialize;

use crate::translator::lang::normalize_lang;
use crate::translator::utils::{http_client, next_request_id, parse_json, read_success_text};

const CAIYUN_URL: &str = "https://interpreter.cyapi.cn/v1/translator";
const CAIYUN_AUTH: &str = "token ssdj273ksdiwi923bsd9";
const CAIYUN_UA: &str = "caiyunInterpreter/5 CFNetwork/1404.0.5 Darwin/22.3.0";

#[derive(Serialize)]
struct CaiyunRequestBody<'a> {
    source: &'a str,
    detect: bool,
    os_type: &'static str,
    device_id: &'static str,
    trans_type: String,
    media: &'static str,
    request_id: u64,
    user_id: &'static str,
    dict: bool,
}

pub fn translate(text: &str, from: &str, to: &str) -> Result<String, String> {
    let source = text.trim();
    if source.is_empty() {
        return Err("text is empty".to_string());
    }

    let from = normalize_lang(from);
    let to = normalize_lang(to);
    let trans_type = format!("{from}2{to}");

    let body = CaiyunRequestBody {
        source,
        detect: true,
        os_type: "ios",
        device_id: "F1F902F7-1780-4C88-848D-71F35D88A602",
        trans_type,
        media: "text",
        request_id: next_request_id(),
        user_id: "",
        dict: true,
    };

    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert("x-authorization", HeaderValue::from_static(CAIYUN_AUTH));
    headers.insert(USER_AGENT, HeaderValue::from_static(CAIYUN_UA));

    let response = http_client()
        .post(CAIYUN_URL)
        .headers(headers)
        .json(&body)
        .send()
        .map_err(|err| format!("request failed: {err}"))?;

    let response_text = read_success_text(response)?;
    let value = parse_json(&response_text)?;

    if let Some(target) = value.get("target").and_then(|v| v.as_str()) {
        return Ok(target.to_string());
    }

    Err(format!("missing target field in response: {response_text}"))
}
