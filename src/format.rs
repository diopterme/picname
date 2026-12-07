//! 이름 형식. `{date}_{make}_{model}_{number}` 같은 글을 해석하고 값을 끼워 넣는다.
use std::fmt;
use std::str::FromStr;

use anyhow::{Context, Error, Result, bail};

use crate::metadata::Fields;

pub const UNKNOWN_DATE: &str = "UnknownDate";
pub const SEPARATORS: [char; 3] = ['_', '-', ' '];
const DEFAULT: &str = "{date}_{make}_{model}_{number}";

#[derive(Debug, Clone, Copy, PartialEq)]
enum Item {
    Date,
    Make,
    Model,
    Number,
}

const ITEMS: [(&str, Item); 4] = [
    ("date", Item::Date),
    ("make", Item::Make),
    ("model", Item::Model),
    ("number", Item::Number),
];

/// 항목과 그 앞의 구분자. 첫 항목의 구분자는 쓰지 않는다.
#[derive(Debug, Clone, PartialEq)]
pub struct Format(Vec<(char, Item)>);

impl Default for Format {
    fn default() -> Self {
        DEFAULT.parse().expect("기본 형식은 올바르다")
    }
}

impl FromStr for Format {
    type Err = Error;

    /// 고정 글자는 받지 않는다: 형식을 바꿨을 때 원래 번호와 구별할 수 없다.
    fn from_str(text: &str) -> Result<Self> {
        let mut items: Vec<(char, Item)> = Vec::new();
        let mut rest = text;
        while items.is_empty() || !rest.is_empty() {
            let mut separator = '_';
            if !items.is_empty() {
                separator = rest.chars().next().unwrap_or_default();
                rest = rest
                    .strip_prefix(SEPARATORS)
                    .context("항목 사이에는 _ - 공백 중 하나를 넣어야 합니다")?;
            }
            let (name, after) = rest
                .strip_prefix('{')
                .and_then(|r| r.split_once('}'))
                .with_context(|| format!("{DEFAULT} 처럼 항목을 구분자 하나로 이어야 합니다"))?;
            let item = ITEMS
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, item)| *item)
                .with_context(|| {
                    format!("{{{name}}} 은 없는 항목입니다. 가능: {{date}} {{make}} {{model}} {{number}}")
                })?;
            if items.iter().any(|(_, i)| *i == item) {
                bail!("{{{name}}} 이 두 번 들어 있습니다");
            }
            items.push((separator, item));
            rest = after;
        }
        // 둘 중 하나라도 없으면 이미 바꾼 이름을 알아보거나 사진을 구별할 수 없다.
        for (needed, name) in [(Item::Date, "{date}"), (Item::Number, "{number}")] {
            if !items.iter().any(|(_, i)| *i == needed) {
                bail!("{name} 이 꼭 있어야 합니다");
            }
        }
        Ok(Self(items))
    }
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, (separator, item)) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, "{separator}")?;
            }
            let name = ITEMS.iter().find(|(_, i)| i == item).map_or("", |(n, _)| n);
            write!(f, "{{{name}}}")?;
        }
        Ok(())
    }
}

impl Format {
    /// 값이 빈 항목은 앞의 구분자와 함께 빠진다.
    pub fn render(&self, fields: &Fields, number: &str) -> String {
        let date = match fields.date {
            Some(d) => d.format("%Y%m%d_%H%M%S").to_string(),
            None => UNKNOWN_DATE.to_string(),
        };
        let mut name = String::new();
        for (separator, item) in &self.0 {
            let value = match item {
                Item::Date => &date,
                Item::Make => fields.make.as_str(),
                Item::Model => fields.model.as_str(),
                Item::Number => number,
            };
            if !name.is_empty() && !value.is_empty() {
                name.push(*separator);
            }
            name.push_str(value);
        }
        name
    }
}
