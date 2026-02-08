use std::time::{SystemTime, UNIX_EPOCH};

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
