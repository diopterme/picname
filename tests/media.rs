use std::fs;

use picname::media::{MEDIA_EXTS, collect, parse_ext, select_exts};

fn all() -> Vec<String> {
    select_exts(&[], &[])
}

fn found(dir: &std::path::Path, recursive: bool) -> Vec<String> {
    let files = collect(dir, recursive, &all()).unwrap();
    files
        .iter()
        .map(|p| p.file_name().unwrap().to_str().unwrap().to_string())
        .collect()
}

#[test]
fn parse_ext_accepts_dot_and_uppercase() {
    assert_eq!(parse_ext(".ARW").unwrap(), "arw");
    assert!(parse_ext("txt").is_err());
}

#[test]
fn select_exts_applies_only_then_exclude() {
    let exts = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(
        select_exts(&exts(&["arw", "mov"]), &exts(&["mov"])),
        exts(&["arw"])
    );
    assert_eq!(all().len(), MEDIA_EXTS.len());
}

#[test]
fn collect_skips_subfolders_hidden_and_other_files() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    for name in ["a.DNG", "b.txt", "._a.dng", ".hidden.dng", "sub/c.mp4"] {
        fs::write(dir.path().join(name), "x").unwrap();
    }
    assert_eq!(found(dir.path(), false), ["a.DNG"]);
    assert_eq!(found(dir.path(), true), ["a.DNG", "c.mp4"]);
}

#[test]
fn collect_never_enters_synology_system_folders() {
    let dir = tempfile::tempdir().unwrap();
    for sub in ["@eaDir", "#recycle"] {
        fs::create_dir(dir.path().join(sub)).unwrap();
        fs::write(dir.path().join(sub).join("thumb.jpg"), "x").unwrap();
    }
    assert!(found(dir.path(), true).is_empty());
}

#[test]
fn collect_single_file_and_missing_target() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.dng");
    fs::write(&file, "x").unwrap();
    assert_eq!(collect(&file, false, &all()).unwrap(), [file]);
    assert!(collect(&dir.path().join("none"), false, &all()).is_err());
}
