mod common;

use std::fs;
use std::path::Path;

use common::names;
use picname::history::{keep_moved, latest, run, save, undo_plan};
use picname::plan::{Group, Move};

fn group(dir: &Path, pairs: &[(&str, &str)]) -> Group {
    pairs
        .iter()
        .map(|(a, b)| Move {
            from: dir.join(a),
            to: dir.join(b),
        })
        .collect()
}

fn write(dir: &Path, list: &[&str]) {
    for name in list {
        fs::write(dir.join(name), name).unwrap();
    }
}

#[test]
fn run_then_undo_restores_names_and_contents() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), &["a.arw", "a.xmp"]);
    let groups = vec![group(dir.path(), &[("a.arw", "b.arw"), ("a.xmp", "b.xmp")])];
    assert!(run(&groups).is_empty());
    assert_eq!(names(dir.path()), ["b.arw", "b.xmp"]);
    assert!(run(&undo_plan(&groups).groups).is_empty());
    assert_eq!(names(dir.path()), ["a.arw", "a.xmp"]);
    assert_eq!(
        fs::read_to_string(dir.path().join("a.arw")).unwrap(),
        "a.arw"
    );
}

#[test]
fn existing_file_is_never_overwritten_and_group_is_rolled_back() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), &["a.arw", "a.xmp", "b.xmp"]);
    let groups = vec![group(dir.path(), &[("a.arw", "b.arw"), ("a.xmp", "b.xmp")])];
    assert_eq!(run(&groups).len(), 1);
    assert_eq!(names(dir.path()), ["a.arw", "a.xmp", "b.xmp"]);
    assert_eq!(
        fs::read_to_string(dir.path().join("b.xmp")).unwrap(),
        "b.xmp"
    );
}

#[test]
fn one_failed_group_does_not_stop_the_others() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), &["a.arw"]);
    let groups = vec![
        group(dir.path(), &[("none.arw", "x.arw")]),
        group(dir.path(), &[("a.arw", "b.arw")]),
    ];
    assert_eq!(run(&groups).len(), 1);
    assert_eq!(names(dir.path()), ["b.arw"]);
}

#[test]
fn undo_tells_deleted_files_from_missing_folders() {
    let dir = tempfile::tempdir().unwrap();
    let deleted = undo_plan(&[group(dir.path(), &[("a.arw", "b.arw")])]);
    assert_eq!(deleted.missing, [dir.path().join("b.arw")]);
    assert!(deleted.errors.is_empty());
    let unmounted = undo_plan(&[group(&dir.path().join("nas"), &[("a.arw", "b.arw")])]);
    assert!(unmounted.missing.is_empty());
    assert_eq!(unmounted.errors.len(), 1);
}

/// 복구까지 실패해 짝이 갈라진 묶음은 기록에 남고, 하나도 안 바뀐 묶음은 빠진다.
#[test]
fn only_moved_groups_stay_in_record_after_failure() {
    let dir = tempfile::tempdir().unwrap();
    let history = dir.path().join("history");
    write(dir.path(), &["new.arw", "half.xmp", "same.arw"]);
    let half = group(
        dir.path(),
        &[("half.arw", "new.arw"), ("half.xmp", "new.xmp")],
    );
    let same = group(dir.path(), &[("same.arw", "other.arw")]);
    let log = save(&history, &[half.clone(), same.clone()]).unwrap();
    keep_moved(&log, &[half.clone(), same.clone()]).unwrap();
    assert_eq!(latest(&history).unwrap().unwrap().1, [half]);
    keep_moved(&log, &[same]).unwrap();
    assert!(latest(&history).unwrap().is_none());
}

#[test]
fn latest_returns_newest_record() {
    let dir = tempfile::tempdir().unwrap();
    let history = dir.path().join("history");
    assert!(latest(&history).unwrap().is_none());
    let old = vec![group(dir.path(), &[("a", "b")])];
    let new = vec![group(dir.path(), &[("c", "d")])];
    save(&history, &old).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(2));
    let path = save(&history, &new).unwrap();
    assert_eq!(latest(&history).unwrap().unwrap(), (path, new));
}
