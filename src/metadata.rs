//! 파일에서 촬영 시각·제조사·모델을 읽는다.
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use anyhow::{Context, Result};
use chrono::{DateTime, Datelike, FixedOffset, Local, NaiveDateTime, TimeZone};
use nom_exif::{EntryValue, Error, ExifTag, Metadata, TrackInfoTag, read_metadata};

use crate::tiff;

/// 영상의 시각이 비어 있으면(0) 1904년으로 읽힌다.
const QUICKTIME_EPOCH_YEAR: i32 = 1904;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Fields {
    /// 촬영지 시계 기준 시각. 없으면 None.
    pub date: Option<NaiveDateTime>,
    pub make: String,
    pub model: String,
}

/// 메타데이터가 없는 정상 파일은 빈 Fields, 읽을 수 없는 파일은 Err.
pub fn read(path: &Path) -> Result<Fields> {
    let mut file = File::open(path)?;
    let mut magic = [0; 2];
    file.read_exact(&mut magic)
        .context("빈 파일이거나 손상된 파일")?;
    if &magic == b"II" || &magic == b"MM" {
        return read_tiff(file);
    }
    match read_metadata(path) {
        Ok(Metadata::Exif(exif)) => Ok(Fields {
            date: exif
                .get(ExifTag::DateTimeOriginal)
                .and_then(EntryValue::as_datetime)
                .or_else(|| {
                    exif.get(ExifTag::CreateDate)
                        .and_then(EntryValue::as_datetime)
                })
                .map(|d| d.into_naive()),
            make: text(exif.get(ExifTag::Make)),
            model: text(exif.get(ExifTag::Model)),
        }),
        Ok(Metadata::Track(track)) => {
            let make = text(track.get(TrackInfoTag::Make));
            let date = track
                .get(TrackInfoTag::CreateDate)
                .and_then(EntryValue::as_datetime)
                .and_then(|d| d.aware())
                .and_then(|d| video_wall_clock(d, &make, &Local));
            Ok(Fields {
                date,
                make,
                model: text(track.get(TrackInfoTag::Model)),
            })
        }
        Err(Error::ExifNotFound | Error::TrackNotFound) => Ok(Fields::default()),
        Err(e) => Err(e.into()),
    }
}

fn read_tiff(file: File) -> Result<Fields> {
    let tags = tiff::read(BufReader::new(file))?;
    Ok(Fields {
        date: tags
            .date
            .and_then(|d| NaiveDateTime::parse_from_str(d.get(..19)?, "%Y:%m:%d %H:%M:%S").ok()),
        make: sanitize(&tags.make.unwrap_or_default()),
        model: sanitize(&tags.model.unwrap_or_default()),
    })
}

/// Apple 영상은 촬영지 시간대가 함께 기록돼 있어 그대로 쓴다.
/// 나머지는 UTC 만 있으므로 실행하는 컴퓨터의 시간대로 바꾼다.
fn video_wall_clock<Tz: TimeZone>(
    date: DateTime<FixedOffset>,
    make: &str,
    local: &Tz,
) -> Option<NaiveDateTime> {
    if date.year() == QUICKTIME_EPOCH_YEAR {
        return None;
    }
    let is_utc_only = date.offset().local_minus_utc() == 0 && make != "Apple";
    Some(if is_utc_only {
        date.with_timezone(local).naive_local()
    } else {
        date.naive_local()
    })
}

fn text(value: Option<&EntryValue>) -> String {
    sanitize(value.and_then(EntryValue::as_str).unwrap_or_default())
}

/// 파일 이름에 쓸 수 있게: 공백은 '_' 로, 금지 문자와 제어 문자는 제거.
fn sanitize(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("_")
        .chars()
        .filter(|c| !c.is_control() && !r#"\/:*?"<>|"#.contains(*c))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const KST: FixedOffset = FixedOffset::east_opt(9 * 3600).unwrap();

    fn wall(date: &str, make: &str) -> Option<String> {
        let date = DateTime::parse_from_rfc3339(date).unwrap();
        video_wall_clock(date, make, &KST).map(|d| d.to_string())
    }

    #[test]
    fn utc_only_video_is_converted_to_local_time() {
        assert_eq!(
            wall("2026-10-11T03:08:41+00:00", "").unwrap(),
            "2026-10-11 12:08:41"
        );
    }

    #[test]
    fn apple_video_keeps_time_of_the_place_it_was_shot() {
        assert_eq!(
            wall("2026-04-10T19:26:30-05:00", "Apple").unwrap(),
            "2026-04-10 19:26:30"
        );
        assert_eq!(
            wall("2026-01-10T19:26:30+00:00", "Apple").unwrap(),
            "2026-01-10 19:26:30"
        );
    }

    #[test]
    fn zero_video_date_is_unknown() {
        assert_eq!(wall("1904-01-01T00:00:00+00:00", ""), None);
    }

    #[test]
    fn sanitize_replaces_spaces_and_drops_forbidden_chars() {
        assert_eq!(sanitize(" Canon  EOS R5 "), "Canon_EOS_R5");
        assert_eq!(sanitize("A/B:C*\0"), "ABC");
        assert_eq!(sanitize("ILCE-7RM4"), "ILCE-7RM4");
    }
}
