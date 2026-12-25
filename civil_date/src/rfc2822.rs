use core::fmt::{self, Write};

use crate::{civil_from_days, days_from_civil, days_in_month};

const WEEKDAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
const MONTHS: [&str; 12] = [
  "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Formats a millisecond Unix timestamp as an RFC 2822 / RFC 5322 UTC date string.
pub fn format_rfc2822_utc(epoch_ms: u64, out: &mut impl Write) -> fmt::Result {
  let secs = epoch_ms / 1_000;
  let day_secs = secs % 86_400;
  let hour = day_secs / 3_600;
  let min = (day_secs % 3_600) / 60;
  let sec = day_secs % 60;

  let days_u64 = secs / 86_400;
  let wday = WEEKDAYS[(days_u64 % 7) as usize];
  let days = days_u64 as i64;

  let (year, month, day) = civil_from_days(days);
  let mon = MONTHS[usize::from(month.saturating_sub(1).min(11))];

  write!(
    out,
    "{wday}, {day:02} {mon} {year:04} {hour:02}:{min:02}:{sec:02} +0000"
  )
}

/// Parses an RFC 2822 / RFC 5322 date-time string into Unix epoch milliseconds.
///
/// Validates calendar month lengths (including leap-year February rules) and
/// rejects dates whose UTC timestamp is before `1970-01-01T00:00:00Z`.
#[must_use]
pub fn parse_rfc2822_ms(raw: &str) -> Option<u64> {
  let clean = match raw.split_once(',') {
    Some((wday, rest)) => {
      if !is_valid_weekday_abbrev(wday.trim()) {
        return None;
      }
      rest.trim()
    }
    None => raw.trim(),
  };

  let mut parts = clean.split_whitespace();
  let day_str = parts.next()?;
  let mon_str = parts.next()?;
  let year_str = parts.next()?;
  let time_str = parts.next()?;

  if !(1..=2).contains(&day_str.len()) {
    return None;
  }
  let day = parse_ascii_u8(day_str)?;
  let month = parse_month_abbrev(mon_str)?;
  if year_str.len() != 4 {
    return None;
  }
  let year = parse_ascii_i64(year_str)?;
  if !(1969..=9999).contains(&year) {
    return None;
  }

  let max_day = days_in_month(year, month);
  if day == 0 || day > max_day {
    return None;
  }

  let (hour, min, sec) = parse_hms(time_str)?;

  let tz_offset_secs = match parts.next() {
    Some(tz_token) => {
      if tz_token.starts_with('(') {
        if !has_closed_comment(tz_token, &mut parts) {
          return None;
        }
        0
      } else {
        let off = parse_tz_offset_secs(tz_token)?;
        if let Some(next) = parts.next()
          && (!next.starts_with('(') || !has_closed_comment(next, &mut parts))
        {
          return None;
        }
        off
      }
    }
    None => 0,
  };

  let days = days_from_civil(year, month, day);
  let secs = days
    .checked_mul(86_400)?
    .checked_add(hour * 3_600 + min * 60 + sec)?
    .checked_sub(tz_offset_secs)?;
  u64::try_from(secs).ok()?.checked_mul(1_000)
}

const fn is_valid_weekday_abbrev(raw: &str) -> bool {
  let b = raw.as_bytes();
  if b.len() != 3 {
    return false;
  }
  let lower = [
    b[0].to_ascii_lowercase(),
    b[1].to_ascii_lowercase(),
    b[2].to_ascii_lowercase(),
  ];
  matches!(
    &lower,
    b"mon" | b"tue" | b"wed" | b"thu" | b"fri" | b"sat" | b"sun"
  )
}

const fn parse_month_abbrev(raw: &str) -> Option<u8> {
  let b = raw.as_bytes();
  if b.len() != 3 {
    return None;
  }
  let lower = [
    b[0].to_ascii_lowercase(),
    b[1].to_ascii_lowercase(),
    b[2].to_ascii_lowercase(),
  ];
  match &lower {
    b"jan" => Some(1),
    b"feb" => Some(2),
    b"mar" => Some(3),
    b"apr" => Some(4),
    b"may" => Some(5),
    b"jun" => Some(6),
    b"jul" => Some(7),
    b"aug" => Some(8),
    b"sep" => Some(9),
    b"oct" => Some(10),
    b"nov" => Some(11),
    b"dec" => Some(12),
    _ => None,
  }
}

fn parse_ascii_u8(s: &str) -> Option<u8> {
  if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
    return None;
  }
  s.parse::<u8>().ok()
}

fn parse_ascii_i64(s: &str) -> Option<i64> {
  if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
    return None;
  }
  s.parse::<i64>().ok()
}

fn parse_hms(raw: &str) -> Option<(i64, i64, i64)> {
  let mut parts = raw.split(':');
  let hour_str = parts.next()?;
  let min_str = parts.next()?;
  let sec_str = parts.next();
  if parts.next().is_some() {
    return None;
  }
  if !(1..=2).contains(&hour_str.len()) || min_str.len() != 2 {
    return None;
  }
  let hour = parse_ascii_i64(hour_str)?;
  let min = parse_ascii_i64(min_str)?;
  let sec = match sec_str {
    Some(s) => {
      if s.len() != 2 {
        return None;
      }
      parse_ascii_i64(s)?
    }
    None => 0,
  };
  if !(0..24).contains(&hour) || !(0..60).contains(&min) || !(0..61).contains(&sec) {
    return None;
  }
  Some((hour, min, sec))
}

const fn parse_two_ascii_digits(hi: u8, lo: u8) -> Option<i64> {
  if hi.is_ascii_digit() && lo.is_ascii_digit() {
    Some(((hi - b'0') as i64) * 10 + ((lo - b'0') as i64))
  } else {
    None
  }
}

fn parse_tz_offset_secs(tz: &str) -> Option<i64> {
  let bytes = tz.as_bytes();
  if bytes.len() == 5 && (bytes[0] == b'+' || bytes[0] == b'-') {
    let th = parse_two_ascii_digits(bytes[1], bytes[2])?;
    let tm = parse_two_ascii_digits(bytes[3], bytes[4])?;
    if !(0..24).contains(&th) || !(0..60).contains(&tm) {
      return None;
    }
    let total = th * 3_600 + tm * 60;
    return Some(if bytes[0] == b'-' { -total } else { total });
  }
  if tz.eq_ignore_ascii_case("utc")
    || tz.eq_ignore_ascii_case("gmt")
    || tz.eq_ignore_ascii_case("ut")
    || tz.eq_ignore_ascii_case("z")
  {
    return Some(0);
  }
  if tz.eq_ignore_ascii_case("edt") {
    return Some(-4 * 3_600);
  }
  if tz.eq_ignore_ascii_case("est") || tz.eq_ignore_ascii_case("cdt") {
    return Some(-5 * 3_600);
  }
  if tz.eq_ignore_ascii_case("cst") || tz.eq_ignore_ascii_case("mdt") {
    return Some(-6 * 3_600);
  }
  if tz.eq_ignore_ascii_case("mst") || tz.eq_ignore_ascii_case("pdt") {
    return Some(-7 * 3_600);
  }
  if tz.eq_ignore_ascii_case("pst") {
    return Some(-8 * 3_600);
  }
  None
}

fn has_closed_comment<'a>(first: &'a str, rest: &mut impl Iterator<Item = &'a str>) -> bool {
  if first.ends_with(')') {
    return rest.next().is_none();
  }
  for tok in rest.by_ref() {
    if tok.ends_with(')') {
      return rest.next().is_none();
    }
  }
  false
}
