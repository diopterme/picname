//! 지원 확장자와 처리 대상 수집.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

/// 확장자를 바꾸면 completions/_picname 도 함께 고친다 (tests/cli.rs 가 검사).
pub const MEDIA_EXTS: [&str; 19] = [
    "arw", "dng", "cr2", "cr3", "nef", "raf", "rw2", "orf", "heic", "hif", "jpg", "jpeg", "tif",
    "tiff", "png", "mov", "mp4", "m4v", "mkv",
];
pub const RAW_EXTS: [&str; 8] = ["arw", "dng", "cr2", "cr3", "nef", "raf", "rw2", "orf"];
pub const SIDECAR_EXTS: [&str; 3] = ["xmp", "acr", "psd"];

pub fn ext_of(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// "ARW", ".arw" → "arw". 지원하지 않는 확장자는 오류.
pub fn parse_ext(text: &str) -> Result<String> {
    let ext = text.trim().trim_start_matches('.').to_lowercase();
    if !MEDIA_EXTS.contains(&ext.as_str()) {
        bail!(
            "지원하지 않는 확장자입니다. 가능: {}",
            MEDIA_EXTS.join(", ")
        );
    }
    Ok(ext)
}

/// only 가 비어 있으면 전체에서 시작하고, exclude 를 뺀다.
pub fn select_exts(only: &[String], exclude: &[String]) -> Vec<String> {
    MEDIA_EXTS
        .iter()
        .map(|e| e.to_string())
        .filter(|e| only.is_empty() || only.contains(e))
        .filter(|e| !exclude.contains(e))
        .collect()
}

/// 파일 또는 폴더에서 처리할 미디어를 정렬해 돌려준다.
pub fn collect(target: &Path, recursive: bool, exts: &[String]) -> io::Result<Vec<PathBuf>> {
    if fs::metadata(target)?.is_file() {
        let wanted = exts.contains(&ext_of(target));
        return Ok(if wanted {
            vec![target.to_path_buf()]
        } else {
            vec![]
        });
    }
    let mut found = Vec::new();
    let mut pending = vec![target.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            // 숨김·AppleDouble(._), Synology 의 @eaDir·#recycle 은 사용자 사진이 아니다.
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with(['.', '@', '#'])
            {
                continue;
            }
            let kind = entry.file_type()?;
            if kind.is_dir() && recursive {
                pending.push(entry.path());
            } else if kind.is_file() && exts.contains(&ext_of(&entry.path())) {
                found.push(entry.path());
            }
        }
    }
    found.sort();
    Ok(found)
}
