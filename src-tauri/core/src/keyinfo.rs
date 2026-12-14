//! Строк дії ключа пристрою (без самого ключа): вікно застосунку й консоль записують дату, консоль попереджає про її наближення.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// За скільки днів до кінця строку консоль починає попереджати.
pub const WARN_DAYS: i64 = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyInfo {
    pub device_id: String,
    pub credential_expires_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    Ok(i64),
    Expiring(i64),
    Expired,
    Unknown,
}

pub fn path(dir: &Path) -> PathBuf {
    dir.join("key.json")
}

pub fn save(dir: &Path, info: &KeyInfo) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(info).map_err(|e| e.to_string())?;
    let file = path(dir);
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, file).map_err(|e| e.to_string())
}

/// Дата кінця строку саме для цього пристрою; запис про інший пристрій не враховується.
pub fn load(dir: &Path, device_id: &str) -> Option<String> {
    let text = std::fs::read_to_string(path(dir)).ok()?;
    let info: KeyInfo = serde_json::from_str(&text).ok()?;
    (info.device_id == device_id).then_some(info.credential_expires_at)
}

/// Кількість днів від 1970-01-01 (алгоритм для григоріанського календаря).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Час RFC 3339 (`2026-12-15T08:59:10+00:00`, `Z`, частки секунди) у секунди від 1970-01-01 UTC.
pub fn parse_rfc3339(value: &str) -> Option<i64> {
    let value = value.trim();
    if !value.is_ascii() || value.len() < 20 {
        return None;
    }
    let number = |from: usize, to: usize| value.get(from..to)?.parse::<i64>().ok();
    let bytes = value.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' || (bytes[10] != b'T' && bytes[10] != b' ') || bytes[13] != b':' || bytes[16] != b':' {
        return None;
    }
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let zone = value[19..].trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    let offset = if zone == "Z" || zone == "z" {
        0
    } else {
        let sign = match zone.as_bytes().first()? {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        if zone.len() != 6 || zone.as_bytes()[3] != b':' {
            return None;
        }
        sign * (zone[1..3].parse::<i64>().ok()? * 3600 + zone[4..6].parse::<i64>().ok()? * 60)
    };
    Some(days_from_civil(year, month, day) * 86400 + hour * 3600 + minute * 60 + second - offset)
}

/// Стан ключа на момент `now` (секунди від 1970-01-01). Дні округлюються вгору: за пів доби до кінця це «1 день».
pub fn state(expires_at: Option<&str>, now: i64) -> KeyState {
    let Some(end) = expires_at.and_then(parse_rfc3339) else {
        return KeyState::Unknown;
    };
    let left = end - now;
    if left <= 0 {
        return KeyState::Expired;
    }
    let days = (left + 86399) / 86400;
    if days <= WARN_DAYS {
        KeyState::Expiring(days)
    } else {
        KeyState::Ok(days)
    }
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_server_and_utc_forms() {
        assert_eq!(parse_rfc3339("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_rfc3339("2026-12-15T08:59:10+00:00"), Some(1797325150));
        assert_eq!(parse_rfc3339("2026-12-15T10:59:10+02:00"), Some(1797325150));
        assert_eq!(parse_rfc3339("2026-12-15T08:59:10.123456+00:00"), Some(1797325150));
        for bad in ["", "2026-12-15", "2026-13-15T08:59:10Z", "2026-12-15T08:59:10", "не дата, а просто рядок тексту"] {
            assert_eq!(parse_rfc3339(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn warns_from_three_days() {
        let end = "2026-12-15T00:00:00Z";
        let t = parse_rfc3339(end).unwrap();
        assert_eq!(state(Some(end), t - 4 * 86400), KeyState::Ok(4));
        assert_eq!(state(Some(end), t - 3 * 86400), KeyState::Expiring(3));
        assert_eq!(state(Some(end), t - 3600), KeyState::Expiring(1));
        assert_eq!(state(Some(end), t), KeyState::Expired);
        assert_eq!(state(None, t), KeyState::Unknown);
        assert_eq!(state(Some("зіпсовано"), t), KeyState::Unknown);
    }

    #[test]
    fn keeps_date_per_device_without_secrets() {
        let dir = std::env::temp_dir().join(format!("info-desktop-core-keyinfo-{}", std::process::id()));
        let info = KeyInfo { device_id: "dev-1".into(), credential_expires_at: "2026-12-15T00:00:00Z".into() };
        save(&dir, &info).unwrap();
        assert_eq!(load(&dir, "dev-1").as_deref(), Some("2026-12-15T00:00:00Z"));
        assert_eq!(load(&dir, "dev-2"), None);
        assert!(!std::fs::read_to_string(path(&dir)).unwrap().contains("secret"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
