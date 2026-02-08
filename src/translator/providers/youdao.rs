use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aes::Aes128;
use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine as _};
use cbc::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
use reqwest::header::USER_AGENT;
use serde_json::Value;

use crate::translator::lang::engine_lang;
use crate::translator::types::TranslateEngine;
use crate::translator::utils::build_youdao_cookie;

const YOUDAO_URL: &str = "https://dict.youdao.com/webtranslate";
const YOUDAO_SIGN_KEY: &str = "Vy4EQ1uwPkUoqvcP1nIu6WiAjxFeA3Y3";
const YOUDAO_AES_KEY: &str =
    "ydsecret://query/key/B*RGygVywfNBwpmBaZg*WT7SIOUP2T0C9WHMZN39j^DAdaZhAnxvGcCY6VYFwnHl";
const YOUDAO_AES_IV: &str =
    "ydsecret://query/iv/C@lZe2YzHtZ2CYgaXKSVfsb7Y4QWHjITPPZ0nQp87fBeJ!Iv6v^6fvi2WN@bYpJ4";

pub fn translate(text: &str, from: &str, to: &str) -> Result<String, String> {
    let source = text.trim();
    if source.is_empty() {
        return Err("text is empty".to_string());
    }

    let from = engine_lang(from, TranslateEngine::Youdao, false);
    let to = engine_lang(to, TranslateEngine::Youdao, true);

    let mystic_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().to_string())
        .unwrap_or_else(|_| "0".to_string());
    let sign_src = format!(
        "client=fanyideskweb&mysticTime={mystic_time}&product=webfanyi&key={YOUDAO_SIGN_KEY}"
    );
    let sign = format!("{:x}", md5::compute(sign_src));

    let mut form = HashMap::new();
    form.insert("i", source.to_string());
    form.insert("from", from);
    form.insert("to", to);
    form.insert("dictResult", "true".to_string());
    form.insert("keyid", "webfanyi".to_string());
    form.insert("sign", sign);
    form.insert("client", "fanyideskweb".to_string());
    form.insert("product", "webfanyi".to_string());
    form.insert("appVersion", "1.0.0".to_string());
    form.insert("vendor", "web".to_string());
    form.insert("pointParam", "client,mysticTime,product".to_string());
    form.insert("mysticTime", mystic_time);
    form.insert("keyfrom", "fanyi.web".to_string());

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|err| format!("failed to create http client: {err}"))?;

    let response = client
        .post(YOUDAO_URL)
        .header(
            USER_AGENT,
            "Mozilla/5.0 (Windows NT 6.2) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/28.0.1464.0 Safari/537.36",
        )
        .header("origin", "https://fanyi.youdao.com")
        .header("referer", "https://fanyi.youdao.com/")
        .header("cookie", build_youdao_cookie())
        .form(&form)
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

    let decrypted = decrypt_response(&response_text)?;
    let value: Value = serde_json::from_str(&decrypted)
        .map_err(|err| format!("invalid decrypted json response: {err}; body={decrypted}"))?;

    if let Some(array) = value.get("translateResult").and_then(|v| v.as_array()) {
        let mut result = String::new();
        for item in array {
            if let Some(target) = item.get("tgt").and_then(|v| v.as_str()) {
                if !result.is_empty() {
                    result.push('\n');
                }
                result.push_str(target);
            }
        }
        if !result.is_empty() {
            return Ok(result);
        }
    }

    if let Some(array) = value.get("translateResult").and_then(|v| v.as_array()) {
        let mut result = String::new();
        for pass in array {
            if let Some(lines) = pass.as_array() {
                for line in lines {
                    if let Some(target) = line.get("tgt").and_then(|v| v.as_str()) {
                        if !result.is_empty() {
                            result.push('\n');
                        }
                        result.push_str(target);
                    }
                }
            }
        }
        if !result.is_empty() {
            return Ok(result);
        }
    }

    Err(format!("missing translateResult field in response: {decrypted}"))
}

fn decrypt_response(cipher_text: &str) -> Result<String, String> {
    let mut normalized = cipher_text.trim().replace('-', "+").replace('_', "/");
    match normalized.len() % 4 {
        0 => {}
        2 => normalized.push_str("=="),
        3 => normalized.push('='),
        _ => return Err("invalid base64 length in youdao response".to_string()),
    }

    let encrypted = BASE64_STANDARD
        .decode(normalized.as_bytes())
        .map_err(|err| format!("invalid base64 in youdao response: {err}"))?;

    let key = md5::compute(YOUDAO_AES_KEY);
    let iv = md5::compute(YOUDAO_AES_IV);
    let key = key.0;
    let iv = iv.0;

    type Aes128CbcDec = cbc::Decryptor<Aes128>;
    let mut buf = encrypted;
    let decrypted = Aes128CbcDec::new(&key.into(), &iv.into())
        .decrypt_padded_mut::<Pkcs7>(&mut buf)
        .map_err(|err| format!("failed to decrypt youdao response: {err}"))?;

    String::from_utf8(decrypted.to_vec())
        .map_err(|err| format!("decrypted youdao response is not utf-8: {err}"))
}
