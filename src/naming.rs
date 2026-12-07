//! 원래 이름에서 남길 부분(일련번호와 -HDR 같은 편집 표시)을 찾는다.
use chrono::{NaiveDate, NaiveDateTime};

use crate::format::{SEPARATORS, UNKNOWN_DATE};
use crate::metadata::Fields;

/// 카메라와 휴대폰이 이름 앞에 붙이는 말.
const CAMERA_WORDS: [&str; 3] = ["IMG", "VID", "PXL"];

/// 어떤 형식으로 바꾼 이름을 넣어도 처음과 같은 번호가 나온다.
/// 그래서 다시 실행해도 이름이 그대로이고, 형식을 바꿔도 값이 겹치지 않는다.
pub fn number_of(fields: &Fields, stem: &str) -> String {
    let mut text = stem.to_string();
    let mut has_date = false;
    while let Some(rest) = fields.date.and_then(|d| remove_date(&text, d)) {
        text = rest;
        has_date = true;
    }
    if let Some(rest) = remove_word(&text, UNKNOWN_DATE) {
        text = rest;
        has_date = true;
    }
    // 모델이 먼저다: 모델 이름 안에 제조사가 들어 있기도 하다 (Canon EOS R5).
    for word in [fields.model.as_str(), fields.make.as_str()]
        .into_iter()
        .chain(CAMERA_WORDS)
    {
        while let Some(rest) = remove_word(&text, word) {
            text = rest;
        }
    }
    let text = text.trim_matches(SEPARATORS);
    if has_date {
        return text.to_string();
    }
    text.find(|c: char| c.is_ascii_digit())
        .map_or(String::new(), |i| text[i..].to_string())
}

/// 촬영일과 하루 이내인 `YYYYMMDD[_HHMMSS]` 를 하나 떼어낸다.
/// 하루 차이를 허용하는 이유: 예전 도구가 영상에 UTC 날짜를 붙였다.
fn remove_date(text: &str, shot: NaiveDateTime) -> Option<String> {
    let mut previous = ' ';
    for (start, c) in text.char_indices() {
        let is_run_start = c.is_ascii_digit() && !previous.is_ascii_digit();
        previous = c;
        if !is_run_start {
            continue;
        }
        let Some((day, rest)) = take_digits(&text[start..], 8) else {
            continue;
        };
        let is_same_day = NaiveDate::parse_from_str(day, "%Y%m%d")
            .is_ok_and(|day| (day - shot.date()).num_days().abs() <= 1);
        if is_same_day {
            let time = rest
                .strip_prefix(['_', '-'])
                .and_then(|r| take_digits(r, 6));
            return Some(join(&text[..start], time.map_or(rest, |(_, after)| after)));
        }
    }
    None
}

/// 앞이 정확히 n 자리 숫자일 때만 (숫자, 나머지).
fn take_digits(text: &str, n: usize) -> Option<(&str, &str)> {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    (end == n).then(|| text.split_at(n))
}

/// 구분자로 둘러싸인 word 를 하나 떼어낸다. 예전 이름의 공백은 '_' 와 같게 본다.
fn remove_word(text: &str, word: &str) -> Option<String> {
    if word.is_empty() {
        return None;
    }
    // 공백과 '_' 는 모두 1바이트라 위치가 어긋나지 않는다.
    text.replace(' ', "_")
        .match_indices(word)
        .map(|(start, _)| (&text[..start], &text[start + word.len()..]))
        .find(|(before, after)| {
            (before.is_empty() || before.ends_with(SEPARATORS))
                && (after.is_empty() || after.starts_with(SEPARATORS))
        })
        .map(|(before, after)| join(before, after))
}

fn join(before: &str, after: &str) -> String {
    let before = before.trim_end_matches(SEPARATORS);
    let after = after.trim_start_matches(SEPARATORS);
    if before.is_empty() || after.is_empty() {
        format!("{before}{after}")
    } else {
        format!("{before}_{after}")
    }
}
