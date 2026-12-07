//! 무엇을 어떤 이름으로 바꿀지 계산한다. 파일은 건드리지 않는다.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::format::Format;
use crate::media::{RAW_EXTS, SIDECAR_EXTS, ext_of};
use crate::metadata::Fields;
use crate::naming::number_of;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Move {
    pub from: PathBuf,
    pub to: PathBuf,
}

/// 함께 움직여야 하는 파일들 (RAW + JPG + 보정 파일).
pub type Group = Vec<Move>;

struct Folder {
    by_stem: HashMap<String, Vec<PathBuf>>,
    /// 이미 쓰이는 파일 이름.
    taken: HashSet<String>,
    /// 이번 실행에서 정한 이름 (확장자 제외).
    given: HashSet<String>,
}

impl Folder {
    fn open(dir: &Path) -> io::Result<Self> {
        let mut folder = Self {
            by_stem: HashMap::new(),
            taken: HashSet::new(),
            given: HashSet::new(),
        };
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            folder.taken.insert(key(&name_of(&path)));
            let stem = key(&stem_of(&path));
            folder.by_stem.entry(stem).or_default().push(path);
        }
        Ok(folder)
    }

    /// 보정 파일은 가장 원본에 가까운 파일의 것이다.
    /// 이 묶음보다 원본에 가까운 파일이 폴더에 있으면 가져가지 않는다.
    fn sidecars_for(
        &self,
        stem: &str,
        media: &[PathBuf],
        claimed: &HashSet<PathBuf>,
    ) -> Vec<PathBuf> {
        let siblings = self.by_stem.get(&key(stem)).map_or(&[][..], Vec::as_slice);
        if siblings.iter().map(|p| rank(p)).max() > media.iter().map(|p| rank(p)).max() {
            return Vec::new();
        }
        let mut sidecars: Vec<PathBuf> = siblings
            .iter()
            .filter(|p| SIDECAR_EXTS.contains(&ext_of(p).as_str()) && !claimed.contains(*p))
            .cloned()
            .collect();
        // 대소문자를 구분하는 디스크에는 DSC1.xmp 와 dsc1.xmp 가 함께 있을 수 있다.
        sidecars.sort_by_key(|p| (ext_of(p), stem_of(p) != stem));
        sidecars.dedup_by_key(|p| ext_of(p));
        sidecars
    }

    /// 묶음 전체가 비어 있는 이름을 찾는다. 겹치면 번호 뒤에 _001, _002 …
    /// 이름 끝이 아니라 번호에 붙여야 번호가 앞에 오는 형식도 다시 실행했을 때 그대로다.
    fn find_free_name(
        &self,
        fields: &Fields,
        number: &str,
        format: &Format,
        members: &[PathBuf],
    ) -> String {
        // 날짜와 번호가 모두 같아야 같은 사진이다. 아니면 확장자가 달라도 이름을 나눈다.
        let may_pair = fields.date.is_some() && !number.is_empty();
        let numbered = |i: u32| match number {
            "" => format!("{i:03}"),
            _ => format!("{number}_{i:03}"),
        };
        std::iter::once(number.to_string())
            .chain((1..).map(numbered))
            .map(|number| format.render(fields, &number))
            .find(|name| {
                (may_pair || !self.given.contains(&key(name)))
                    && members
                        .iter()
                        .all(|m| !self.taken.contains(&key(&format!("{name}.{}", ext_of(m)))))
            })
            .expect("번호는 끝없이 만들 수 있다")
    }
}

/// 비교용 이름. macOS·Windows 는 대소문자를, macOS 는 한글 자모 조합 방식도 구분하지 않는다.
fn key(name: &str) -> String {
    name.nfc().collect::<String>().to_lowercase()
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn stem_of(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// 원본에 가까운 정도. DNG 는 카메라 RAW 에서 변환한 것일 수 있다.
fn rank(path: &Path) -> u8 {
    match ext_of(path).as_str() {
        "dng" => 1,
        ext if RAW_EXTS.contains(&ext) => 2,
        _ => 0,
    }
}

pub fn plan(items: &[(PathBuf, Fields)], format: &Format) -> io::Result<Vec<Group>> {
    // 같은 폴더·같은 원래 이름·같은 새 이름이면 한 묶음이다.
    let mut groups: BTreeMap<(PathBuf, String, String), (&Fields, Vec<PathBuf>)> = BTreeMap::new();
    for (path, fields) in items {
        let stem = stem_of(path);
        let name = format.render(fields, &number_of(fields, &stem));
        if name.eq_ignore_ascii_case(&stem) {
            continue;
        }
        let dir = path.parent().unwrap_or(Path::new("")).to_path_buf();
        groups
            .entry((dir, stem, name))
            .or_insert((fields, Vec::new()))
            .1
            .push(path.clone());
    }

    let mut folders: HashMap<PathBuf, Folder> = HashMap::new();
    let mut claimed: HashSet<PathBuf> = HashSet::new();
    let mut result = Vec::new();
    for ((dir, stem, _), (fields, media)) in groups {
        if !folders.contains_key(&dir) {
            folders.insert(dir.clone(), Folder::open(&dir)?);
        }
        let folder = folders.get_mut(&dir).expect("바로 위에서 넣었다");
        let sidecars = folder.sidecars_for(&stem, &media, &claimed);
        claimed.extend(sidecars.iter().cloned());
        let members: Vec<PathBuf> = media.into_iter().chain(sidecars).collect();
        let number = number_of(fields, &stem);
        let free_name = folder.find_free_name(fields, &number, format, &members);
        let group: Group = members
            .into_iter()
            .map(|from| {
                let to = dir.join(format!("{free_name}.{}", ext_of(&from)));
                Move { from, to }
            })
            .collect();
        folder
            .taken
            .extend(group.iter().map(|m| key(&name_of(&m.to))));
        folder.given.insert(key(&free_name));
        result.push(group);
    }
    Ok(result)
}
