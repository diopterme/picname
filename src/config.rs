//! 사용자 설정. ~/.config/picname/config.toml 에 저장한다.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::format::Format;

/// 모르는 항목은 오류로 알린다. 오타가 조용히 무시되면 엉뚱한 이름으로 바뀐다.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    format: Option<String>,
}

/// XDG_CONFIG_HOME 이 있으면 따르고, 없으면 ~/.config 를 쓴다.
pub fn default_path() -> Result<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join(".config")))
        .map(|dir| dir.join("picname").join("config.toml"))
        .context("홈 폴더를 찾을 수 없습니다")
}

/// 설정 파일이나 format 항목이 없으면 기본 형식.
pub fn load_format(path: &Path) -> Result<Format> {
    let context = || format!("설정 파일 {}", path.display());
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Format::default()),
        Err(e) => return Err(e).with_context(context),
    };
    let config: Config = toml::from_str(&text).with_context(context)?;
    match config.format {
        Some(format) => format.parse().with_context(context),
        None => Ok(Format::default()),
    }
}

pub fn save_format(path: &Path, format: &Format) -> Result<()> {
    let context = || format!("설정을 저장할 수 없습니다 {}", path.display());
    let config = Config {
        format: Some(format.to_string()),
    };
    let text = toml::to_string(&config)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).with_context(context)?;
    }
    fs::write(path, text).with_context(context)
}
