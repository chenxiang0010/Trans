use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;

const HTTP_TIMEOUT: Duration = Duration::from_secs(10);

pub fn http_client() -> &'static reqwest::blocking::Client {
    static CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::blocking::Client::builder()
            .timeout(HTTP_TIMEOUT)
            .build()
            .expect("failed to create http client")
    })
}

pub fn read_success_text(response: reqwest::blocking::Response) -> Result<String, String> {
    let status = response.status();
    let text = response
        .text()
        .map_err(|err| format!("failed to read response body: {err}"))?;

    if !status.is_success() {
        return Err(format!("Http Request Error\nHttp Status: {status}\n{text}"));
    }

    Ok(text)
}

pub fn parse_json(text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|err| format!("invalid json response: {err}; body={text}"))
}

pub fn next_request_id() -> u64 {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    millis % 1_000_000_000
}

pub fn build_youdao_cookie() -> String {
    let seed = next_request_id();
    let a = seed % 100_000_000;
    let b = (seed / 3) % 255;
    let c = (seed / 5) % 255;
    let d = (seed / 7) % 255;
    let e = (seed / 11) % 255;
    let ncoo_1 = (seed / 13) % 100_000_000;
    let ncoo_2 = (seed / 17) % 100_000_000;
    format!(
        "OUTFOX_SEARCH_USER_ID={a}@{b}.{c}.{d}.{e}; OUTFOX_SEARCH_USER_ID_NCOO={ncoo_1}.{ncoo_2}"
    )
}
