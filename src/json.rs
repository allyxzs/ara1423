//! Minimal numeric-field extraction from a flat JSON object (std only).

pub fn get_number(body: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let start = body.find(&pat)? + pat.len();
    let rest = body[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (i, c) in rest.char_indices() {
        if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E') {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 { None } else { rest[..end].parse().ok() }
}
