//! 실제 이름 변경. 기존 파일은 절대 덮어쓰지 않는다.
use std::fs;
use std::io;
use std::path::Path;

use anyhow::{Result, bail};

use crate::plan::Move;

// ponytail: 확인과 변경 사이에 다른 프로그램이 같은 이름을 만들면 덮어쓸 수 있다.
// 문제가 되면 macOS renamex_np(RENAME_EXCL), Linux renameat2 로 바꾼다.
fn rename_no_overwrite(from: &Path, to: &Path) -> io::Result<()> {
    if to.symlink_metadata().is_ok() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("같은 이름의 파일이 이미 있습니다: {}", to.display()),
        ));
    }
    fs::rename(from, to)
}

/// 묶음을 모두 바꾼다. 하나라도 실패하면 이미 바꾼 것을 되돌려 짝이 갈라지지 않게 한다.
pub fn rename_group(group: &[Move]) -> Result<()> {
    for (i, m) in group.iter().enumerate() {
        let Err(error) = rename_no_overwrite(&m.from, &m.to) else {
            continue;
        };
        let mut message = format!("{}: {error}", m.from.display());
        for done in group[..i].iter().rev() {
            if let Err(e) = rename_no_overwrite(&done.to, &done.from) {
                message += &format!("\n    복구 실패 {}: {e}", done.to.display());
            }
        }
        bail!(message);
    }
    Ok(())
}
