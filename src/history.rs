//! 되돌리기 기록. 이름을 바꾸기 전에 먼저 저장해 중간에 꺼져도 되돌릴 수 있다.
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use chrono::Utc;

use crate::plan::{Group, Move};
use crate::rename::rename_group;

/// 기본 위치는 ~/.picname/history. 테스트는 PICNAME_HISTORY_DIR 로 바꾼다.
pub fn default_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("PICNAME_HISTORY_DIR") {
        return Ok(dir.into());
    }
    let home = std::env::home_dir().context("홈 폴더를 찾을 수 없습니다")?;
    Ok(home.join(".picname").join("history"))
}

pub fn save(dir: &Path, groups: &[Group]) -> Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = dir.join(format!("{}.json", Utc::now().format("%Y%m%dT%H%M%S%6f")));
    write(&path, groups)?;
    Ok(path)
}

/// 다 쓴 다음에 .json 이름을 붙인다. 쓰다 만 기록이 남으면 이전 기록까지 막힌다.
fn write(path: &Path, groups: &[Group]) -> Result<()> {
    let temporary = path.with_extension("tmp");
    let mut file = File::create(&temporary)?;
    file.write_all(&serde_json::to_vec_pretty(groups)?)?;
    file.sync_all()?;
    fs::rename(&temporary, path)?;
    Ok(())
}

/// 실패한 실행의 기록에서 하나도 바뀌지 않은 묶음을 뺀다. 남는 것이 없으면 기록을 지운다.
/// 원래 파일이 그대로 있다고 확인된 묶음만 뺀다: 연결이 끊겼을 때 기록을 잃지 않는다.
pub fn keep_moved(log: &Path, groups: &[Group]) -> Result<()> {
    let moved: Vec<Group> = groups
        .iter()
        .filter(|g| !g.iter().all(|m| matches!(exists(&m.from), Ok(true))))
        .cloned()
        .collect();
    if moved.is_empty() {
        fs::remove_file(log)?;
        return Ok(());
    }
    write(log, &moved)
}

/// 가장 최근 기록. 파일 이름이 시각이라 이름순 마지막이 최신이다.
pub fn latest(dir: &Path) -> Result<Option<(PathBuf, Vec<Group>)>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "json") {
            files.push(path);
        }
    }
    let Some(path) = files.into_iter().max() else {
        return Ok(None);
    };
    let groups = serde_json::from_slice(&fs::read(&path)?)
        .with_context(|| format!("기록을 읽을 수 없습니다 {}", path.display()))?;
    Ok(Some((path, groups)))
}

#[derive(Debug, Default)]
pub struct Undo {
    pub groups: Vec<Group>,
    /// 새 이름도 원래 이름도 없는 파일. 지웠거나 다른 곳으로 옮긴 것이다.
    pub missing: Vec<PathBuf>,
    /// 폴더가 없거나 읽을 수 없어 확인하지 못한 곳.
    pub errors: BTreeSet<String>,
}

/// 기록과 지금 파일을 비교해 되돌릴 것을 추린다. 이미 되돌린 파일은 뺀다.
pub fn undo_plan(groups: &[Group]) -> Undo {
    let mut undo = Undo::default();
    for group in groups {
        match undo_group(group) {
            Ok((back, missing)) => {
                undo.missing.extend(missing);
                if !back.is_empty() {
                    undo.groups.push(back);
                }
            }
            Err(e) => {
                undo.errors.insert(format!("{e:#}"));
            }
        }
    }
    undo
}

fn undo_group(group: &[Move]) -> Result<(Group, Vec<PathBuf>)> {
    let mut back = Group::new();
    let mut missing = Vec::new();
    for m in group.iter().rev() {
        // 디스크가 연결되지 않은 것을 '지운 파일' 로 착각하면 기록을 잃는다.
        let dir = m.to.parent().unwrap_or(Path::new(""));
        if !dir.is_dir() {
            bail!("폴더를 찾을 수 없습니다: {}", dir.display());
        }
        let check =
            |path| exists(path).with_context(|| format!("읽을 수 없습니다 {}", dir.display()));
        if check(&m.to)? {
            back.push(Move {
                from: m.to.clone(),
                to: m.from.clone(),
            });
        } else if !check(&m.from)? {
            missing.push(m.to.clone());
        }
    }
    Ok((back, missing))
}

/// Path::exists 와 달리 권한·연결 오류를 '없음' 으로 보지 않고, 끊어진 링크도 있는 것으로 본다.
fn exists(path: &Path) -> io::Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// 묶음마다 실행하고 실패 메시지를 모은다. 하나가 실패해도 나머지는 계속한다.
pub fn run(groups: &[Group]) -> Vec<String> {
    groups
        .iter()
        .filter_map(|g| rename_group(g).err())
        .map(|e| format!("{e:#}"))
        .collect()
}
