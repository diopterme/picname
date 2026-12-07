mod common;

use std::fs;
use std::path::Path;

use picname::format::Format;
use picname::metadata;
use picname::plan::{Group, plan};

const NEW: &str = "20231022_210440_SONY_ILCE-7RM4";

fn plan_files(dir: &Path, names: &[&str]) -> Vec<Group> {
    plan_with(dir, names, &Format::default())
}

fn plan_with(dir: &Path, names: &[&str], format: &Format) -> Vec<Group> {
    let items: Vec<_> = names
        .iter()
        .map(|n| (dir.join(n), metadata::read(&dir.join(n)).unwrap()))
        .collect();
    plan(&items, format).unwrap()
}

fn targets(groups: &[Group]) -> Vec<String> {
    let name = |p: &Path| p.file_name().unwrap().to_str().unwrap().to_string();
    let mut names: Vec<_> = groups.iter().flatten().map(|m| name(&m.to)).collect();
    names.sort();
    names
}

#[test]
fn correct_name_is_skipped_even_with_uppercase_extension() {
    let dir = tempfile::tempdir().unwrap();
    let name = format!("{NEW}_1142-HDR.DNG");
    common::sony(dir.path(), &name);
    assert!(plan_files(dir.path(), &[&name]).is_empty());
}

#[test]
fn pair_with_sidecar_shares_one_name() {
    let dir = tempfile::tempdir().unwrap();
    common::sony(dir.path(), "DSC1.ARW");
    common::sony(dir.path(), "DSC1.tif");
    fs::write(dir.path().join("DSC1.XMP"), "x").unwrap();
    let groups = plan_files(dir.path(), &["DSC1.ARW", "DSC1.tif"]);
    assert_eq!(groups.len(), 1);
    let expected = ["arw", "tif", "xmp"].map(|e| format!("{NEW}_1.{e}"));
    assert_eq!(targets(&groups), expected);
}

#[test]
fn sidecar_stays_with_raw_that_is_not_being_renamed() {
    let dir = tempfile::tempdir().unwrap();
    common::sony(dir.path(), "DSC1.nef");
    common::sony(dir.path(), "DSC1.tif");
    fs::write(dir.path().join("DSC1.xmp"), "x").unwrap();
    let groups = plan_files(dir.path(), &["DSC1.tif"]);
    assert_eq!(targets(&groups), [format!("{NEW}_1.tif")]);
}

#[test]
fn same_target_in_one_run_gets_number() {
    let dir = tempfile::tempdir().unwrap();
    common::sony(dir.path(), "a.dng");
    common::sony(dir.path(), "b.dng");
    let groups = plan_files(dir.path(), &["a.dng", "b.dng"]);
    assert_eq!(
        targets(&groups),
        [format!("{NEW}.dng"), format!("{NEW}_001.dng")]
    );
}

#[test]
fn whole_group_moves_aside_when_sidecar_name_is_taken() {
    let dir = tempfile::tempdir().unwrap();
    common::sony(dir.path(), "DSC1.dng");
    fs::write(dir.path().join("DSC1.xmp"), "mine").unwrap();
    fs::write(dir.path().join(format!("{NEW}_1.xmp")), "other").unwrap();
    let groups = plan_files(dir.path(), &["DSC1.dng"]);
    let expected = ["dng", "xmp"].map(|e| format!("{NEW}_1_001.{e}"));
    assert_eq!(targets(&groups), expected);
}

#[test]
fn collision_number_is_stable_when_number_comes_first() {
    let dir = tempfile::tempdir().unwrap();
    let format: Format = "{number}_{date}".parse().unwrap();
    common::sony(dir.path(), "1_20231022_210440.dng");
    common::sony(dir.path(), "DSC1.dng");
    let groups = plan_with(dir.path(), &["1_20231022_210440.dng", "DSC1.dng"], &format);
    assert_eq!(targets(&groups), ["1_001_20231022_210440.dng"]);
    common::sony(dir.path(), "1_001_20231022_210440.dng");
    assert!(plan_with(dir.path(), &["1_001_20231022_210440.dng"], &format).is_empty());
}

#[test]
fn sidecar_stays_with_camera_raw_when_only_dng_is_renamed() {
    let dir = tempfile::tempdir().unwrap();
    common::sony(dir.path(), "DSC1.arw");
    common::sony(dir.path(), "DSC1.dng");
    fs::write(dir.path().join("DSC1.xmp"), "x").unwrap();
    let groups = plan_files(dir.path(), &["DSC1.dng"]);
    assert_eq!(targets(&groups), [format!("{NEW}_1.dng")]);
}

/// 번호가 없으면 같은 초에 찍은 다른 사진일 수 있다. 보정 파일이 섞이면 안 된다.
#[test]
fn unrelated_photos_without_number_do_not_become_a_pair() {
    let dir = tempfile::tempdir().unwrap();
    common::sony(dir.path(), "beach.dng");
    common::sony(dir.path(), "holiday.tif");
    fs::write(dir.path().join("holiday.xmp"), "x").unwrap();
    let groups = plan_files(dir.path(), &["beach.dng", "holiday.tif"]);
    let expected = [".dng", "_001.tif", "_001.xmp"].map(|end| format!("{NEW}{end}"));
    assert_eq!(targets(&groups), expected);
}

/// macOS 는 한글을 풀어 쓴 이름(NFD)과 합친 이름(NFC)을 같은 파일로 본다.
#[test]
fn names_are_compared_like_the_file_system_does() {
    const NFC: &str = "\u{D5A5}";
    const NFD: &str = "\u{1112}\u{1163}\u{11BC}";
    let dir = tempfile::tempdir().unwrap();
    common::sony(dir.path(), &format!("DSC1-{NFC}.arw"));
    fs::write(dir.path().join(format!("dsc1-{NFD}.xmp")), "x").unwrap();
    fs::write(dir.path().join(format!("{NEW}_1-{NFD}.arw")), "other").unwrap();
    let groups = plan_files(dir.path(), &[&format!("DSC1-{NFC}.arw")]);
    let expected = ["arw", "xmp"].map(|e| format!("{NEW}_1-{NFC}_001.{e}"));
    assert_eq!(targets(&groups), expected);
}
