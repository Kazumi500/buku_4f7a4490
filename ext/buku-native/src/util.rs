//! Dates, periods, Indonesian labels and JSON field helpers.

use serde_json::Value;

pub const MONTHS: [&str; 12] = [
    "Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September", "Oktober",
    "November", "Desember",
];

pub fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    secs.to_string()
}

pub fn is_leap(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month_num(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 30,
    }
}

/// True for a real calendar date written as YYYY-MM-DD.
pub fn valid_date(date: &str) -> bool {
    let b = date.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let (Ok(y), Ok(m), Ok(d)) = (date[0..4].parse::<i64>(), date[5..7].parse::<i64>(), date[8..10].parse::<i64>())
    else {
        return false;
    };
    (1..=12).contains(&m) && d >= 1 && d <= days_in_month_num(y, m)
}

pub fn valid_period(period: &str) -> bool {
    valid_date(&format!("{period}-01"))
}

pub fn period_of(date: &str) -> String {
    date.chars().take(7).collect()
}

pub fn period_of_opt(date: &str) -> Option<String> {
    if valid_date(date) { Some(period_of(date)) } else { None }
}

pub fn period_label(period: &str) -> String {
    let y: i64 = period[0..4].parse().unwrap_or(0);
    let m: usize = period[5..7].parse().unwrap_or(0);
    if (1..=12).contains(&m) {
        format!("{} {}", MONTHS[m - 1], y)
    } else {
        period.to_string()
    }
}

pub fn add_months(period: &str, delta: i64) -> String {
    let mut y: i64 = period[0..4].parse().unwrap_or(2026);
    let mut m: i64 = period[5..7].parse().unwrap_or(1) - 1 + delta;
    y += m.div_euclid(12);
    m = m.rem_euclid(12) + 1;
    format!("{y:04}-{m:02}")
}

pub fn month_days(period: &str) -> Vec<String> {
    let y: i64 = period[0..4].parse().unwrap_or(2026);
    let m: i64 = period[5..7].parse().unwrap_or(1);
    (1..=days_in_month_num(y, m)).map(|d| format!("{period}-{d:02}")).collect()
}

pub fn last_day(period: &str) -> String {
    let y: i64 = period[0..4].parse().unwrap_or(2026);
    let m: i64 = period[5..7].parse().unwrap_or(1);
    format!("{period}-{:02}", days_in_month_num(y, m))
}

/// Today's date (local time on Windows via the system clock offset is not needed for dates here;
/// the app passes its own today when it matters). Uses UTC date.
pub fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let z = secs.div_euclid(86400) + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn fmt_rp(n: i64) -> String {
    let neg = n < 0;
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    format!("{}Rp{}", if neg { "-" } else { "" }, out)
}

pub fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return "0".to_string();
    }
    let rounded = (v * 100.0).round() / 100.0;
    let neg = rounded < 0.0;
    let abs = rounded.abs();
    let whole = abs.trunc() as i64;
    let frac = ((abs - abs.trunc()) * 100.0).round() as i64;
    let digits = whole.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    if frac > 0 {
        out.push(',');
        out.push_str(&format!("{frac:02}"));
    }
    format!("{}{}", if neg { "-" } else { "" }, out)
}

/// Plain decimal text for CSV and data fields (dot decimal, no grouping).
pub fn fmt_plain_f64(v: f64) -> String {
    if !v.is_finite() {
        return "0".to_string();
    }
    let mut s = format!("{:.4}", v);
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    if s == "-0" { "0".to_string() } else { s }
}

pub fn round_i(v: f64) -> i64 {
    if v.is_finite() { v.round() as i64 } else { 0 }
}

/// Normalises a period argument; empty means the current month.
pub fn norm_period(p: &str) -> String {
    if valid_period(p) { p.to_string() } else { period_of(&today()) }
}

// ---------- JSON helpers ----------

pub fn jstr(v: &Value, key: &str) -> String {
    v.get(key)
        .map(|x| match x {
            Value::String(s) => s.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        })
        .unwrap_or_default()
}

pub fn jtrim(v: &Value, key: &str) -> String {
    jstr(v, key).trim().to_string()
}

pub fn ji64(v: &Value, key: &str) -> i64 {
    match v.get(key) {
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f.round() as i64)).unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<f64>().map(|f| f.round() as i64).unwrap_or(0),
        Some(Value::Bool(b)) => *b as i64,
        _ => 0,
    }
}

pub fn jf64(v: &Value, key: &str) -> f64 {
    match v.get(key) {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

pub fn jopt_i64(v: &Value, key: &str) -> Option<i64> {
    match v.get(key) {
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() { None } else { t.parse::<i64>().ok() }
        }
        _ => None,
    }
}

pub fn jbool(v: &Value, key: &str) -> bool {
    match v.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
        _ => false,
    }
}

pub fn jarr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(|x| x.as_array()).map(|a| a.as_slice()).unwrap_or(&[])
}

pub fn jopt_str(v: &Value, key: &str) -> Option<String> {
    let s = jtrim(v, key);
    if s.is_empty() { None } else { Some(s) }
}
