//! Numbers and times as an interface writes them.

/// 1204 as "1,204".
pub fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// 0.42 as "42 %".
pub fn percent(f: f32) -> String {
    format!("{} %", (f * 100.0).round() as u32)
}

/// "Today", "3 days ago", "2 months ago" for a time `then` seen from `now` (unix seconds).
pub fn ago(now: i64, then: i64) -> String {
    let days = ((now - then).max(0) / 86_400) as u32;
    match days {
        0 => "Today".to_string(),
        1 => "Yesterday".to_string(),
        2..=13 => format!("{days} days ago"),
        14..=59 => format!("{} weeks ago", days / 7),
        _ => format!("{} months ago", days / 30),
    }
}

/// Bytes as "29.5 GB".
pub fn size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} B")
    } else if v >= 100.0 {
        format!("{v:.0} {}", UNITS[u])
    } else {
        format!("{v:.1} {}", UNITS[u])
    }
}

/// Seconds as "3 h 25 min".
pub fn duration(secs: u64) -> String {
    let (d, h, m) = (secs / 86_400, secs / 3600 % 24, secs / 60 % 60);
    if d > 0 {
        format!("{d} d {h} h {m:02} min")
    } else if h > 0 {
        format!("{h} h {m:02} min")
    } else {
        format!("{m} min")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_times() {
        assert_eq!((thousands(7), thousands(1204), thousands(1_000_000)), ("7".into(), "1,204".into(), "1,000,000".into()));
        assert_eq!(percent(0.416), "42 %");
        assert_eq!((ago(100, 100), ago(86_400 * 2, 0), ago(86_400 * 21, 0), ago(86_400 * 90, 0)), ("Today".into(), "2 days ago".into(), "3 weeks ago".into(), "3 months ago".into()));
        assert_eq!((size(512), size(1536), size(200 * 1024 * 1024)), ("512 B".into(), "1.5 KB".into(), "200 MB".into()));
        assert_eq!((duration(59), duration(3600 + 5 * 60), duration(86_400 + 60)), ("0 min".into(), "1 h 05 min".into(), "1 d 0 h 01 min".into()));
    }
}
