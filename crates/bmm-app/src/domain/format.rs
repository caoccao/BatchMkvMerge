/*
*   Copyright (c) 2026-2027. caoccao.com Sam Cao
*   All rights reserved.

*   Licensed under the Apache License, Version 2.0 (the "License");
*   you may not use this file except in compliance with the License.
*   You may obtain a copy of the License at

*   http://www.apache.org/licenses/LICENSE-2.0

*   Unless required by applicable law or agreed to in writing, software
*   distributed under the License is distributed on an "AS IS" BASIS,
*   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
*   See the License for the specific language governing permissions and
*   limitations under the License.
*/

//! Size, bit-rate, duration and clock-time labels.

use std::time::{Duration, SystemTime};

use bmm_core::config::{ConfigFormatField, ConfigFormatting, FormatPrecision, FormatUnit, SizeUnits};
use bmm_core::media_track::{MediaTrackCounts, MediaTrackType};

const KIBI: f64 = 1024.0;
const MEBI: f64 = 1_048_576.0;
const GIBI: f64 = 1_073_741_824.0;
const TEBI: f64 = 1_099_511_627_776.0;

/// The divisor and label of each step of a unit ladder, smallest first.
fn tiers(field: &ConfigFormatField) -> &'static [(f64, &'static str)] {
  let steps = match field.size_units {
    SizeUnits::Binary => &[(KIBI, "K"), (MEBI, "M"), (GIBI, "G"), (TEBI, "T")],
    SizeUnits::Decimal => &[(1e3, "K"), (1e6, "M"), (1e9, "G"), (1e12, "T")],
  };
  let count = match field.unit {
    FormatUnit::K => 1,
    FormatUnit::KM => 2,
    FormatUnit::KMG => 3,
    FormatUnit::KMGT => 4,
  };
  &steps[..count]
}

fn decimal_places(precision: &FormatPrecision) -> usize {
  match precision {
    FormatPrecision::Zero => 0,
    FormatPrecision::One => 1,
    FormatPrecision::Two => 2,
    FormatPrecision::Three => 3,
  }
}

/// Drop trailing fraction zeros and a trailing dot: `1.50` → `1.5`, `2.00` →
/// `2`. Integers are left alone.
fn trim_fraction_zeros(value: &str) -> &str {
  let mut value = value;
  if value.rfind('.').is_some_and(|dot| dot > 0) {
    value = value.trim_end_matches('0');
  }
  value.strip_suffix('.').unwrap_or(value)
}

/// The largest ladder step the value reaches, with `field`'s precision; the
/// plain number below the first step; empty for negative or non-finite values.
fn format_value(value: f64, field: &ConfigFormatField, suffix: &str) -> String {
  if !value.is_finite() || value < 0.0 {
    return String::new();
  }
  let decimals = decimal_places(&field.precision);
  for (divisor, label) in tiers(field).iter().rev() {
    if value >= *divisor {
      return format!(
        "{}{label}{suffix}",
        trim_fraction_zeros(&format!("{:.*}", decimals, value / divisor))
      );
    }
  }
  format!("{value}{suffix}")
}

/// The configured field of a track type; chapters, attachments and anything
/// else use the default (two decimals, K/M/G/T).
fn field_for(formatting: Option<&ConfigFormatting>, track_type: MediaTrackType, bit_rate: bool) -> ConfigFormatField {
  let stream = formatting.and_then(|formatting| match track_type {
    MediaTrackType::Video => Some(&formatting.video),
    MediaTrackType::Audio => Some(&formatting.audio),
    MediaTrackType::Subtitles => Some(&formatting.subtitle),
    _ => None,
  });
  match stream {
    Some(stream) if bit_rate => stream.bit_rate.clone(),
    Some(stream) => stream.size.clone(),
    None => ConfigFormatField::default(),
  }
}

/// A track's byte count with the configured size precision and unit, e.g.
/// `1.5GB`.
pub fn format_track_size(bytes: f64, track_type: MediaTrackType, formatting: Option<&ConfigFormatting>) -> String {
  format_value(bytes, &field_for(formatting, track_type, false), "B")
}

/// A whole file uses the video size settings, as in BetterMediaInfo.
pub fn format_file_size(bytes: f64, formatting: &ConfigFormatting) -> String {
  format_value(bytes, &formatting.video.size, "B")
}

/// A track's bit rate with the configured precision and unit, e.g. `640Kbps`.
pub fn format_track_bit_rate(bps: f64, track_type: MediaTrackType, formatting: Option<&ConfigFormatting>) -> String {
  format_value(bps, &field_for(formatting, track_type, true), "bps")
}

/// The emoji the track table and the card summary show for a row type
/// (`TRACK_TYPE_EMOJI`); `❓` for an unknown type.
pub fn track_type_emoji(track_type: MediaTrackType) -> &'static str {
  match track_type {
    MediaTrackType::Video => "🎞️",
    MediaTrackType::Audio => "🔊",
    MediaTrackType::Subtitles => "💬",
    MediaTrackType::Chapters => "📑",
    MediaTrackType::Attachment => "📎",
    MediaTrackType::Buttons => "🔘",
    MediaTrackType::Unknown => "❓",
  }
}

/// A unit's track counts as a card summary shows them: count and emoji per
/// type that has any, e.g. `1 🎞️ 2 🔊 3 💬`; empty without tracks.
pub fn format_track_counts(counts: &MediaTrackCounts) -> String {
  [
    (counts.video, track_type_emoji(MediaTrackType::Video)),
    (counts.audio, track_type_emoji(MediaTrackType::Audio)),
    (counts.subtitles, track_type_emoji(MediaTrackType::Subtitles)),
    (counts.chapters, track_type_emoji(MediaTrackType::Chapters)),
    (counts.attachments, track_type_emoji(MediaTrackType::Attachment)),
  ]
  .into_iter()
  .filter(|(count, _)| *count > 0)
  .map(|(count, emoji)| format!("{count} {emoji}"))
  .collect::<Vec<_>>()
  .join(" ")
}

/// A container's mux date (UTC, as the parser stores it) in the local time
/// zone, `2026-05-24 09:00:00` in every language. `None` without a date; a
/// value that is no date is shown as it is.
pub fn format_encoded_date(date_utc: Option<&str>) -> Option<String> {
  format_encoded_date_in(date_utc, &chrono::Local)
}

/// [`format_encoded_date`] in the time zone `tz`. A date or year alone means
/// midnight UTC, and a date-time without an offset means local time.
pub fn format_encoded_date_in<Tz: chrono::TimeZone>(date_utc: Option<&str>, tz: &Tz) -> Option<String>
where
  Tz::Offset: std::fmt::Display,
{
  use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
  let raw = date_utc?.trim();
  if raw.is_empty() {
    return None;
  }
  let instant: Option<DateTime<Utc>> = DateTime::parse_from_rfc3339(raw)
    .map(|date| date.with_timezone(&Utc))
    .ok()
    .or_else(|| {
      NaiveDate::parse_from_str(raw, "%Y-%m-%d")
        .ok()
        .or_else(|| {
          (raw.len() == 4)
            .then(|| raw.parse::<i32>().ok())
            .flatten()
            .and_then(|year| NaiveDate::from_ymd_opt(year, 1, 1))
        })
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .map(|midnight| midnight.and_utc())
    });
  let shown = match instant {
    Some(instant) => instant.with_timezone(tz).naive_local(),
    None => match NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S") {
      Ok(local) => local,
      Err(_) => return Some(raw.to_string()),
    },
  };
  Some(shown.format("%Y-%m-%d %H:%M:%S").to_string())
}

/// A queue row's Start or End: the local time of day as `HH:MM:SS`; `--:--:--`
/// without one.
pub fn format_clock(time: Option<SystemTime>) -> String {
  format_clock_in(time, &chrono::Local)
}

/// [`format_clock`] in the time zone `tz`.
pub fn format_clock_in<Tz: chrono::TimeZone>(time: Option<SystemTime>, tz: &Tz) -> String
where
  Tz::Offset: std::fmt::Display,
{
  match time {
    Some(time) => chrono::DateTime::<chrono::Utc>::from(time)
      .with_timezone(tz)
      .format("%H:%M:%S")
      .to_string(),
    None => "--:--:--".to_string(),
  }
}

/// `HH:MM:SS` with whole seconds rounded down (hours keep growing past 99);
/// `--:--:--` when there is no duration (not started, or a negative span).
pub fn format_hms(duration: Option<Duration>) -> String {
  let Some(duration) = duration else {
    return "--:--:--".to_string();
  };
  let total = duration.as_secs();
  format!("{:02}:{:02}:{:02}", total / 3600, (total % 3600) / 60, total % 60)
}

#[cfg(test)]
mod tests {
  use super::*;
  use bmm_core::config::ConfigStreamFormat;

  fn field(precision: FormatPrecision, unit: FormatUnit) -> ConfigFormatField {
    ConfigFormatField {
      precision,
      unit,
      size_units: SizeUnits::Binary,
    }
  }

  #[test]
  fn formats_track_counts_like_the_card_summary() {
    assert_eq!(format_track_counts(&MediaTrackCounts::default()), "");
    let counts = MediaTrackCounts {
      video: 1,
      audio: 2,
      subtitles: 0,
      chapters: 1,
      attachments: 3,
    };
    assert_eq!(format_track_counts(&counts), "1 🎞️ 2 🔊 1 📑 3 📎");
  }

  #[test]
  fn every_row_type_has_an_emoji() {
    let emojis: Vec<&str> = [
      MediaTrackType::Video,
      MediaTrackType::Audio,
      MediaTrackType::Subtitles,
      MediaTrackType::Buttons,
      MediaTrackType::Chapters,
      MediaTrackType::Attachment,
      MediaTrackType::Unknown,
    ]
    .into_iter()
    .map(track_type_emoji)
    .collect();
    assert_eq!(emojis, ["🎞️", "🔊", "💬", "🔘", "📑", "📎", "❓"]);
  }

  #[test]
  fn formats_file_sizes_using_video_size_settings() {
    let mut formatting = ConfigFormatting::default();
    formatting.video.size.size_units = SizeUnits::Decimal;
    assert_eq!(format_file_size(1000.0, &formatting), "1KB");
    formatting.video.size.size_units = SizeUnits::Binary;
    let format_file_size = |value| format_file_size(value, &formatting);
    assert_eq!(format_file_size(0.0), "0B");
    assert_eq!(format_file_size(512.0), "512B");
    assert_eq!(format_file_size(1023.0), "1023B");
    assert_eq!(format_file_size(1024.0), "1KB");
    assert_eq!(format_file_size(1025.0), "1KB");
    assert_eq!(format_file_size(1536.0), "1.5KB");
    assert_eq!(format_file_size(1.25 * GIBI), "1.25GB");
    assert_eq!(format_file_size(3.0 * TEBI), "3TB");
    assert_eq!(format_file_size(2048.0 * TEBI), "2048TB");
    // Rust rounds an exact tie to even: 1152 / 1024 = 1.125.
    assert_eq!(format_file_size(1152.0), "1.12KB");
    assert_eq!(format_file_size(1160.0), "1.13KB");
    assert_eq!(format_file_size(-0.0), "-0B");
    for invalid in [-1.0, f64::NAN, f64::INFINITY] {
      assert_eq!(format_file_size(invalid), "");
    }
  }

  #[test]
  fn honours_precision_and_unit() {
    let cases = [
      (FormatPrecision::Zero, FormatUnit::KMGT, 1.6 * MEBI, "2MB"),
      // Exact ties round to even: 1.25 → 1.2, 4.75 → 4.8.
      (FormatPrecision::One, FormatUnit::KMGT, 1.25 * MEBI, "1.2MB"),
      (FormatPrecision::Two, FormatUnit::K, MEBI, "1024KB"),
      (FormatPrecision::Two, FormatUnit::KM, 5.0 * GIBI, "5120MB"),
      (FormatPrecision::Two, FormatUnit::KMG, 2.0 * TEBI, "2048GB"),
      (FormatPrecision::Three, FormatUnit::KMGT, 1152.0, "1.125KB"),
    ];
    for (precision, unit, value, expected) in cases {
      assert_eq!(format_value(value, &field(precision, unit), "B"), expected, "{value}");
    }
  }

  #[test]
  fn decimal_units_use_powers_of_one_thousand() {
    let cases = [
      (FormatUnit::KM, 999.0, "999B"),
      (FormatUnit::K, 1234.0, "1.234KB"),
      (FormatUnit::KM, 1e6, "1MB"),
      (FormatUnit::KM, 2.5e9, "2500MB"),
      (FormatUnit::KMG, 2.5e9, "2.5GB"),
      (FormatUnit::KMGT, 4.75e12, "4.75TB"),
    ];
    for (unit, value, expected) in cases {
      let field = ConfigFormatField {
        precision: FormatPrecision::Three,
        unit,
        size_units: SizeUnits::Decimal,
      };
      assert_eq!(format_value(value, &field, "B"), expected, "{value}");
    }
  }

  #[test]
  fn picks_the_track_type_field() {
    let formatting = ConfigFormatting {
      video: ConfigStreamFormat::default(),
      audio: ConfigStreamFormat {
        bit_rate: ConfigFormatField {
          size_units: SizeUnits::Decimal,
          ..field(FormatPrecision::Zero, FormatUnit::KM)
        },
        size: field(FormatPrecision::One, FormatUnit::KM),
      },
      subtitle: ConfigStreamFormat {
        bit_rate: field(FormatPrecision::Two, FormatUnit::K),
        size: field(FormatPrecision::Zero, FormatUnit::K),
      },
    };
    let formatting = Some(&formatting);
    assert_eq!(
      format_track_bit_rate(640_000.0, MediaTrackType::Audio, formatting),
      "640Kbps"
    );
    assert_eq!(
      format_track_size(1.5 * GIBI, MediaTrackType::Audio, formatting),
      "1536MB"
    );
    // 2.5 KB is an exact tie and rounds to even.
    assert_eq!(format_track_size(2_560.0, MediaTrackType::Subtitles, formatting), "2KB");
    assert_eq!(
      format_track_bit_rate(640_000.0, MediaTrackType::Video, formatting),
      if cfg!(target_os = "macos") {
        "640Kbps"
      } else {
        "625Kbps"
      }
    );
    // Chapters, attachments and no formatting use the default field.
    let default_size = if cfg!(target_os = "macos") { "1.61GB" } else { "1.5GB" };
    assert_eq!(
      format_track_size(1.5 * GIBI, MediaTrackType::Attachment, formatting),
      default_size
    );
    assert_eq!(format_track_size(1.5 * GIBI, MediaTrackType::Audio, None), default_size);
    assert_eq!(format_track_bit_rate(800.0, MediaTrackType::Audio, None), "800bps");
  }

  #[test]
  fn trims_fraction_zeros() {
    assert_eq!(trim_fraction_zeros("1.50"), "1.5");
    assert_eq!(trim_fraction_zeros("2.00"), "2");
    assert_eq!(trim_fraction_zeros("100"), "100");
    assert_eq!(trim_fraction_zeros("100.0"), "100");
    assert_eq!(trim_fraction_zeros("0.05"), "0.05");
  }

  #[test]
  fn shows_clock_times_in_the_time_zone() {
    let tokyo = chrono::FixedOffset::east_opt(9 * 3600).unwrap();
    // 2026-05-24T07:27:25Z.
    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_779_607_645);
    assert_eq!(format_clock_in(Some(time), &chrono::Utc), "07:27:25");
    assert_eq!(format_clock_in(Some(time), &tokyo), "16:27:25");
    assert_eq!(format_clock_in(None, &tokyo), "--:--:--");
    assert_eq!(format_clock(None), "--:--:--");
  }

  #[test]
  fn shows_encoded_dates_in_the_time_zone() {
    let tokyo = chrono::FixedOffset::east_opt(9 * 3600).unwrap();
    let utc = chrono::Utc;
    assert_eq!(format_encoded_date_in(None, &utc), None);
    assert_eq!(format_encoded_date_in(Some(" "), &utc), None);
    assert_eq!(
      format_encoded_date_in(Some("2026-05-24T00:00:00Z"), &tokyo).as_deref(),
      Some("2026-05-24 09:00:00")
    );
    assert_eq!(
      format_encoded_date_in(Some("2026-05-23T20:30:15-03:00"), &utc).as_deref(),
      Some("2026-05-23 23:30:15")
    );
    // A date or year alone is midnight UTC.
    assert_eq!(
      format_encoded_date_in(Some("2024-01-02"), &tokyo).as_deref(),
      Some("2024-01-02 09:00:00")
    );
    assert_eq!(
      format_encoded_date_in(Some("2024"), &tokyo).as_deref(),
      Some("2024-01-01 09:00:00")
    );
    // Without an offset the time is already local.
    assert_eq!(
      format_encoded_date_in(Some("2024-03-04T05:06:07"), &tokyo).as_deref(),
      Some("2024-03-04 05:06:07")
    );
    assert_eq!(
      format_encoded_date_in(Some("last spring"), &utc).as_deref(),
      Some("last spring")
    );
  }

  #[test]
  fn formats_durations_as_hours_minutes_seconds() {
    assert_eq!(format_hms(None), "--:--:--");
    assert_eq!(format_hms(Some(Duration::ZERO)), "00:00:00");
    assert_eq!(format_hms(Some(Duration::from_millis(3_661_999))), "01:01:01");
    assert_eq!(format_hms(Some(Duration::from_secs(100 * 3600 + 59))), "100:00:59");
  }
}
