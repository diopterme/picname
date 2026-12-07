mod common;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use common::names;
use picname::media::MEDIA_EXTS;

const NEW: &str = "20231022_210440_SONY_ILCE-7RM4";

/// root/photos 에서 실행하고 기록은 root/history, 설정은 root/config 에 둔다.
fn picname(root: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_picname"))
        .args(args)
        .current_dir(root.join("photos"))
        .env("PICNAME_HISTORY_DIR", root.join("history"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // 묻기 전에 끝나는 명령은 입력을 받지 않으므로 쓰기 실패는 정상이다.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn setup(files: &[&str]) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("photos")).unwrap();
    for name in files {
        common::sony(&root.path().join("photos"), name);
    }
    root
}

#[test]
fn renames_only_after_y() {
    let root = setup(&["DSC1.arw"]);
    let photos = root.path().join("photos");
    for input in ["", "\n", "n\n"] {
        assert!(picname(root.path(), &[], input).status.success());
        assert_eq!(names(&photos), ["DSC1.arw"]);
    }
    assert!(picname(root.path(), &[], "y\n").status.success());
    assert_eq!(names(&photos), [format!("{NEW}_1.arw")]);
}

#[test]
fn undo_goes_back_one_run_at_a_time() {
    let root = setup(&["DSC1.arw"]);
    let photos = root.path().join("photos");
    picname(root.path(), &["-y"], "");
    common::sony(&photos, "DSC2.arw");
    picname(root.path(), &["-y"], "");
    assert!(picname(root.path(), &["undo", "-y"], "").status.success());
    assert_eq!(names(&photos), [format!("{NEW}_1.arw"), "DSC2.arw".into()]);
    assert!(picname(root.path(), &["undo", "-y"], "").status.success());
    assert_eq!(names(&photos), ["DSC1.arw", "DSC2.arw"]);
    let output = picname(root.path(), &["undo"], "");
    assert!(String::from_utf8_lossy(&output.stdout).contains("되돌릴 기록이 없습니다"));
}

#[test]
fn broken_file_is_skipped_and_does_not_affect_others() {
    let root = setup(&["DSC1.arw"]);
    let photos = root.path().join("photos");
    fs::write(photos.join("DSC9.jpg"), "").unwrap();
    let output = picname(root.path(), &["-y"], "");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("건너뜀"));
    assert_eq!(names(&photos), [format!("{NEW}_1.arw"), "DSC9.jpg".into()]);
}

#[test]
fn only_and_exclude_limit_files() {
    let root = setup(&["DSC1.arw", "DSC2.dng", "DSC3.tif"]);
    picname(
        root.path(),
        &["-y", "--only", "ARW,.dng", "--exclude", "dng"],
        "",
    );
    let expected = [format!("{NEW}_1.arw"), "DSC2.dng".into(), "DSC3.tif".into()];
    assert_eq!(names(&root.path().join("photos")), expected);
}

#[test]
fn wrong_extension_and_missing_folder_are_errors() {
    let root = setup(&[]);
    assert!(
        !picname(root.path(), &["--only", "txt"], "")
            .status
            .success()
    );
    assert!(!picname(root.path(), &["없는폴더"], "").status.success());
}

#[test]
fn nothing_is_renamed_when_history_cannot_be_saved() {
    let root = setup(&["DSC1.arw"]);
    fs::write(root.path().join("history"), "폴더가 아니라 파일").unwrap();
    assert!(!picname(root.path(), &["-y"], "").status.success());
    assert_eq!(names(&root.path().join("photos")), ["DSC1.arw"]);
}

#[test]
fn saved_format_is_used_until_overridden_by_option() {
    let root = setup(&["DSC1.arw"]);
    let photos = root.path().join("photos");
    let saved = picname(root.path(), &["config", "format", "{date}_{number}"], "");
    assert!(saved.status.success());
    let shown = picname(root.path(), &["config", "format"], "");
    assert_eq!(String::from_utf8_lossy(&shown.stdout), "{date}_{number}\n");
    picname(root.path(), &["-y"], "");
    assert_eq!(names(&photos), ["20231022_210440_1.arw"]);
    picname(
        root.path(),
        &["-y", "--format", "{number}-{model}-{date}"],
        "",
    );
    assert_eq!(names(&photos), ["1-ILCE-7RM4-20231022_210440.arw"]);
}

#[test]
fn nothing_is_renamed_when_format_is_wrong() {
    let root = setup(&["DSC1.arw"]);
    let wrong = ["-y", "--format", "{date}"];
    assert!(!picname(root.path(), &wrong, "").status.success());
    let config = root.path().join("config").join("picname");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("config.toml"), "format = \"{lens}\"").unwrap();
    assert!(!picname(root.path(), &["-y"], "").status.success());
    assert_eq!(names(&root.path().join("photos")), ["DSC1.arw"]);
}

#[test]
fn completion_lists_every_extension() {
    let script = include_str!("../completions/_picname");
    assert!(script.contains(&format!("exts=({})", MEDIA_EXTS.join(" "))));
}

#[test]
fn undo_restores_other_folders_and_keeps_record_when_one_is_missing() {
    let root = setup(&[]);
    let photos = root.path().join("photos");
    for sub in ["a", "b"] {
        fs::create_dir(photos.join(sub)).unwrap();
        common::sony(&photos.join(sub), "DSC1.arw");
    }
    picname(root.path(), &["-y", "-r"], "");
    fs::rename(photos.join("a"), photos.join("away")).unwrap();
    assert!(!picname(root.path(), &["undo", "-y"], "").status.success());
    assert_eq!(names(&photos.join("b")), ["DSC1.arw"]);
    fs::rename(photos.join("away"), photos.join("a")).unwrap();
    assert!(picname(root.path(), &["undo", "-y"], "").status.success());
    assert_eq!(names(&photos.join("a")), ["DSC1.arw"]);
}

#[test]
fn record_of_missing_files_is_dropped_only_after_y() {
    let root = setup(&["DSC1.arw"]);
    let photos = root.path().join("photos");
    let away = root.path().join("away.arw");
    let renamed = photos.join(format!("{NEW}_1.arw"));
    picname(root.path(), &["-y"], "");
    fs::rename(&renamed, &away).unwrap();
    for (args, input) in [(&["undo", "-y"][..], ""), (&["undo"][..], "n\n")] {
        assert!(!picname(root.path(), args, input).status.success());
    }
    fs::rename(&away, &renamed).unwrap();
    assert!(picname(root.path(), &["undo", "-y"], "").status.success());
    assert_eq!(names(&photos), ["DSC1.arw"]);

    picname(root.path(), &["-y"], "");
    fs::remove_file(&renamed).unwrap();
    assert!(picname(root.path(), &["undo"], "y\n").status.success());
    assert!(names(&root.path().join("history")).is_empty());
}

#[cfg(unix)]
#[test]
fn undo_keeps_record_when_folder_cannot_be_read() {
    use std::os::unix::fs::PermissionsExt;
    let root = setup(&["DSC1.arw"]);
    let photos = root.path().join("photos");
    let sub = photos.join("sub");
    fs::create_dir(&sub).unwrap();
    common::sony(&sub, "DSC2.arw");
    picname(root.path(), &["-y", "sub"], "");
    fs::set_permissions(&sub, fs::Permissions::from_mode(0o600)).unwrap();
    let locked = picname(root.path(), &["undo", "-y"], "");
    fs::set_permissions(&sub, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(!locked.status.success());
    assert!(picname(root.path(), &["undo", "-y"], "").status.success());
    assert_eq!(names(&sub), ["DSC2.arw"]);
}
